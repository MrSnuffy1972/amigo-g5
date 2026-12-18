# Game 3228 (CrackDown v1.1 1711): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03228). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2133239 top-level bytes in 17 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 59 of 59 named (0 author symbols), 59 of 59 described (34 by rule, 17 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 297 of 297 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 768 bytes, 10 functions |
| Independent decoder cross-check (Ghidra against capstone) | 700 of 700 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 187679 |
| code | 2156 |
| data | 1943388 |
| padding | 16 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 103 | 10 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 78 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 188 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 87 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 16 |
| Crackdown.bin (raw code file, load address unknown) | 1 | 200 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |

## Cases handled

- CrackDown_v1.1_1711/CrackDown_v1.1_1711_hdf/CrackDown/Disk.1: raw disk image (927744 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- CrackDown_v1.1_1711/CrackDown_v1.1_1711.hdf: hard-disk image (AmigaDOS OFS, 2304 blocks): its filesystem parses and all 10 files in it are byte-identical to the extracted tree CrackDown_v1.1_1711_hdf, which is recovered file by file; no block outside the filesystem holds data
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 4 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 76 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 102 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 52 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- CrackDown_v1.1_1711/CrackDown_v1.1_1711_hdf/CrackDown/Crackdown.bin: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- CrackDown_v1.1_1711/CrackDown_v1.1_1711_hdf/CrackDown/Disk.1: 4 logged loads cover 178176 bytes of the image
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 34 bytes, added as run-time units
- 1 packed track region(s), 749568 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- Crackdown.bin (raw code file, load address unknown)

## Copy protection found

- `update_interrupt_vectors` (game.slave): Updates interrupt vector table entries by copying code addresses to specific memory locations, clears a control register, sets a bit in a hardware port, then jumps to an indirect address. Kind: copy protection. Pass path: The routine modifies interrupt vectors and then executes a jumptable, suggesting it's checking for a specific environment or condition (e.g., disk/track integrity) before proceeding. The call to `u0__sub_022C()` followed by vector updates i.
- `configure_dma_channels` (runtime segment an address): Sets up DMA channel configuration registers including ADKCON, DMACON, and DSKSYNC, performs comparison operations between values, and manages bit manipulation on a hardware port register based on the comparison results. Kind: disk track sync check. Pass path: the branch where uVar4 == uVar2 (no delay loop executed), and CIAB_PRB remains unchanged, indicating correct disk sync was detected.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `update_interrupt_vectors`: Updates interrupt vector table entries by copying code addresses to specific memory locations, clears a control register, sets a bit in a hardware port, then jumps to an indirect address.
- `initialize_hardware_vectors`: Sets up multiple hardware interrupt vectors and DMA configuration registers by loading addresses from various code locations into memory-mapped control registers, then jumps to a fixed address.
- `frag_movem_lea_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was zero, then calls another routine, then copies 8 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `read_keyboard_input`: Reads a byte from the keyboard serial register, performs bit manipulation on it, checks against specific values, updates a global counter, and stores the processed byte in a memory location pointed by a2.
- `tiny_clr_rts`: Small routine of 2 instructions that clears (a2), then returns.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d6, then loads 0 into d7, then copies 244 to d6, then copies 529 to d7, then copies d6 to a fixed memory address, then copies d7 to a fixed memory address, then returns.
- `calculate_coordinates`: Saves all registers to stack, performs arithmetic operations on two word values, multiplies them by a constant, then calls another routine before restoring registers and returning the modified values.
- `frag_movem_movea_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies an address to the memory at an offset from a6, then returns.
- `decode_bitstream`: Processes a bitstream by reading bits from memory, handling various decoding cases based on bit patterns, and writing decoded data to a buffer while managing bit buffer refill operations.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_dma_and_interrupts`: Configures DMA channels and interrupt settings by setting up memory pointers, checking status flags, and writing values to custom hardware registers including color and timer controls.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_andi_nop_ori_move_dbra_rts`: Short code fragment that masks the memory at an offset from a2 with 254, then pauses for one no-operation step (2 times in a row), then merges 1 into the memory at an offset from a2, then copies 8000 to d4, then loops back while counting down d4, then returns.
- `configure_dma_channels`: Sets up DMA channel configuration registers including ADKCON, DMACON, and DSKSYNC, performs comparison operations between values, and manages bit manipulation on a hardware port register based on the comparison results.
- `frag_sub_ori_bsr_subq_bne_andi_rts`: Short code fragment that subtracts d3 from d2, then merges 2 into the memory at an offset from a2, then calls another routine, then subtracts 1 from d2, then branches if the last result was not zero, then masks the memory at an offset from a2 with 253, then returns.
- `frag_move_ori_andi_rts`: Short code fragment that copies d0 to a fixed memory address, then merges 136 into the memory at an offset from a2, then masks the memory at an offset from a2 with 247, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d4, then masks d4 with 2, then branches if the last result was zero, then copies d4 to the memory at an offset from a0, then copies 16384 to the memory at an offset from a0, then returns.
- `frag_move_andi_btst_bne_ori_rts`: Short code fragment that copies the memory at an offset from a2 to d2, then masks d2 with 251, then tests bit 0 of d0, then branches if the last result was not zero, then merges 4 into d2, then copies d2 to the memory at an offset from a2, then returns.
- `process_data_blocks`: Initializes data processing by setting up memory locations, reads word values from specific addresses, performs bitwise operations on them, and continues processing until a condition is met while updating a checksum.
- `decode_bitstream_2`: Processes a bitstream similar to routine R3, reading bits from memory, handling decoding cases based on bit patterns, and writing decoded data to a buffer while managing bit buffer refill operations.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count_2`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_lea_moveq_tst_beq_subq_addq_dbra_r`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d0, then tests the memory at a0, then branches if the last result was zero, then subtracts 1 from the memory at a0, then adds 8 to a0, then loops back while counting down d0, then returns.
- `update_collision_data`: Processes collision detection data by calculating memory addresses using shift and add operations, updates byte values in a table based on comparisons, and sets up hardware registers for graphics and input handling.
- `setup_audio_dma`: Configures audio DMA settings by setting up registers and pointers, performs multiple iterations of data processing through a loop, and calls another routine to handle audio initialization.
- `initialize_graphics`: Sets up graphics register values and performs conditional updates to a data structure based on bitwise operations with a global value, then configures DMA and interrupt settings before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### Crackdown.bin (raw code file, load address unknown)

- `wait_for_vertical_sync`: Waits for vertical blanking period by polling a hardware status register until a specific condition is met, then sets up color and display registers before proceeding with further operations.
- `process_input_and_dma`: Processes input data and manages DMA channel configuration by calling multiple subroutines, testing bit flags, and performing conditional operations based on hardware status checks.
- `frag_andi_nop_ori_move_dbra_rts_2`: Short code fragment that masks the memory at an offset from a2 with 254, then pauses for one no-operation step (2 times in a row), then merges 1 into the memory at an offset from a2, then copies 8000 to d4, then loops back while counting down d4, then returns.
- `update_dma_control`: Modifies DMA control registers and a hardware port based on comparison results between a global variable and input value, with conditional looping and bit manipulation.
- `frag_move_andi_beq_rts_2`: Short code fragment that copies the memory at an offset from a0 to d4, then masks d4 with 2, then branches if the last result was zero, then copies d4 to the memory at an offset from a0, then copies 16384 to the memory at an offset from a0, then returns.
- `frag_move_andi_btst_bne_ori_rts_2`: Short code fragment that copies the memory at an offset from a2 to d2, then masks d2 with 251, then tests bit 0 of d0, then branches if the last result was not zero, then merges 4 into d2, then copies d2 to the memory at an offset from a2, then returns.
- `process_data_blocks_2`: Initializes data processing by setting up memory locations, reads word values from specific addresses, performs bitwise operations on them, and continues processing until a condition is met while updating a checksum.
- `decode_bitstream_3`: Processes a bitstream similar to routines R3 and R6, reading bits from memory, handling decoding cases based on bit patterns, and writing decoded data to a buffer while managing bit buffer refill operations.
- `bk_refill_bit_buffer_3`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count_3`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `pack_flags_and_shift_values`: Adds d1 to d2, shifts left by 8 setting bit 1 of d2 on carry, shifts d1 left by 8 setting bit 2 on carry, tests bit 0 of d0 to set bit 0 of d2, then combines the shifted values and returns the flag byte in the low word of d0.
