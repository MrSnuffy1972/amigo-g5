# Game 6098 (captain dynamo (1992)(codemasters)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06098). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901396 top-level bytes in 65 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 22 of 22 named (0 author symbols), 22 of 22 described (3 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 222 of 222 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 49756 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 553 of 553 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 1614 |
| data | 306536 |
| padding | 8030 |
| unused | 585216 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Captain Dynamo (1992)(Codemasters).adf:VC | 1 | 185 | 3 |
| Captain Dynamo (1992)(Codemasters).adf:bootblock | 1 | 300 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 2 |
| Captain Dynamo (1992)(Codemasters).adf:VC#unpacked | 1 | 0 | 0 |
| Captain Dynamo (1992)(Codemasters).adf:DEMODAT#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP2: Imploder Data (xfd)-packed, unpacked with ancient (2202 -> 5120 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP3: Imploder Data (xfd)-packed, unpacked with ancient (2036 -> 5120 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:PANEL.RAW: Imploder Data (xfd)-packed, unpacked with ancient (3376 -> 7712 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP4: Imploder Data (xfd)-packed, unpacked with ancient (1882 -> 5120 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP5: Imploder Data (xfd)-packed, unpacked with ancient (1990 -> 5120 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP6: Imploder Data (xfd)-packed, unpacked with ancient (2086 -> 5120 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:DEMODAT: Imploder Data (xfd)-packed, unpacked with ancient (2020 -> 3568 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP7: Imploder Data (xfd)-packed, unpacked with ancient (774 -> 5120 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP8: Imploder Data (xfd)-packed, unpacked with ancient (728 -> 5120 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:FIN.PIC: Imploder Data (xfd)-packed, unpacked with ancient (3744 -> 30752 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP1: Imploder Data (xfd)-packed, unpacked with ancient (3264 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP2: Imploder Data (xfd)-packed, unpacked with ancient (2816 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP3: Imploder Data (xfd)-packed, unpacked with ancient (3986 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP4: Imploder Data (xfd)-packed, unpacked with ancient (3146 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP5: Imploder Data (xfd)-packed, unpacked with ancient (1856 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP6: Imploder Data (xfd)-packed, unpacked with ancient (1760 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP7: Imploder Data (xfd)-packed, unpacked with ancient (1146 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:HEIGHTMAP8: Imploder Data (xfd)-packed, unpacked with ancient (1564 -> 81920 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:TIFONT.RAW: Imploder Data (xfd)-packed, unpacked with ancient (1026 -> 1924 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:DMUS1: Imploder Data (xfd)-packed, unpacked with ancient (10968 -> 37488 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:BLOCKS3.RAW: Imploder Data (xfd)-packed, unpacked with ancient (29510 -> 64032 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:DMUS2: Imploder Data (xfd)-packed, unpacked with ancient (5536 -> 14110 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:DMUS3: Imploder Data (xfd)-packed, unpacked with ancient (6832 -> 31362 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:BLOCKS1.RAW: Imploder Data (xfd)-packed, unpacked with ancient (33128 -> 64032 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:STARS: Imploder Data (xfd)-packed, unpacked with ancient (306 -> 1288 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:LOGO.RAW: Imploder Data (xfd)-packed, unpacked with ancient (1216 -> 2208 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:SPRITES.RAW: Imploder Data (xfd)-packed, unpacked with ancient (64030 -> 166464 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:PRESENT.RAW: Imploder Data (xfd)-packed, unpacked with ancient (5484 -> 40992 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:BLOCKS2.RAW: Imploder Data (xfd)-packed, unpacked with ancient (39154 -> 64032 bytes)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:MAP1: Imploder Data (xfd)-packed, unpacked with ancient (2044 -> 5120 bytes)
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 23 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 20 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:VC: crunched executable unpacked with ancient scan (IMP: File Imploder, 30508 -> 46188 bytes), 16 of 16 windows confirmed in reference RAM, loaded at an address: recovered as u4
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:DEMODAT#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- captain dynamo (1992)(codemasters)/Captain Dynamo (1992)(Codemasters).adf:VC: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 49756 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 4608 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Captain Dynamo (1992)(Codemasters).adf:VC

- `initialize_stack_and_interrupts`: Sets the stack pointer to a fixed offset, configures an interrupt vector, and triggers a system trap.
- `initialize_hardware`: Initializes hardware registers including DMA control, interrupt enable, and interrupt request registers with specific values, clears a color register, and sets up a global variable with a magic number before calling another routine.
- `decode_compressed_data`: Decompresses compressed data from a source pointer to a destination buffer using a custom decoding algorithm that processes bits and bytes in a loop, returning a status code indicating success or failure.

### Captain Dynamo (1992)(Codemasters).adf:bootblock

- `setup_interrupts`: Sets up interrupt and DMA hardware by writing specific values to control registers, clears a color register, copies data from a source pointer to a destination address using a loop that processes 256 bytes.
- `clear_memory_block`: Clears a memory block starting at address loaded from offset 0 of a pointer, continuing until reaching the stack pointer address, using a loop that increments the pointer and clears each long word.
- `initialize_hardware_and_copy_block`: Writes constants to a global and to a CIA-B register, saves two address values into globals and calls several routines.
- `frag_lea_bset_bclr_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_lea_bset_bclr_rts_2`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then clears bit 3 of the memory at a0, then sets bit 3 of the memory at a0, then returns.
- `compute_hash_and_lookup`: Computes a hash value from input data using multiplication and addition operations, then looks up the result in a table to find a matching entry.
- `compare_and_copy`: Compares bytes from two memory locations, increments a pointer on match, and copies data from one location to another based on calculated loop counts.
- `divide_index_and_compare`: Divides a value by eleven and compares the quotient's low word with a stored word in a structure.
- `update_bit_flags`: Updates bit flags in a memory location based on comparisons between two word values, setting or clearing specific bits depending on the comparison results and performing additional operations when certain conditions are met.
- `frag_move_bra_rts`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 84 to the memory at an offset from a3, then copies 64 to the memory at an offset from a3, then jumps to another point in the code, then returns.
- `frag_move_btst_beq_bclr_rts`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 100 to the memory at an offset from a3, then copies 8 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a3, then returns.
- `toggle_bit_while_status_set`: Sets bit 1 of a control byte, then repeatedly pulses bit 0 and calls a helper while a status bit in a global stays set.
- `configure_disk_sync_transfer`: Writes disk DMA control words: it sets a sync word, a buffer pointer taken from a structure, and transfer length words, waiting on a global status bit and a CIA-A status bit along the way.
- `validate_and_copy_data`: Validates data by comparing computed values with expected results, then copies processed data segments to a destination buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_eor_pea_move_lea`: Short code fragment that exclusive-ors d6 into the memory at a6, then exclusive-ors d6 into the memory at an offset from a6, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0.
- `copy_and_clear_memory_blocks`: Copies memory blocks from source to destination in reverse or forward direction based on pointer comparison, then clears remaining memory with zeros.
- `xor_stack_word_and_accumulate`: XORs the long value in d6 into two consecutive longs at the address in a6, then reloads a6 from offset 2 on the supervisor stack and reads the word at offset 0 of that stack frame, masking it with 42783.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `xor_memory_blocks_check_sentinel`: XORs d6 into two longs at the address in a6, then saves d0/a0 on the stack, raises the interrupt priority to 5, and loads a pointer from a global variable.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (add.w, add.w) and then falls through into the code that follows, with no return of its own.
