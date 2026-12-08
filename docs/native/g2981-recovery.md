# Game 2981 (Brides of Dracula): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02981). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (909664 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 60 raw-word lines |
| Functions named and described | pass, 112 of 112 named (0 author symbols), 112 of 112 described (48 by rule, 55 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1071 of 1072 (99.91%) |
| Recovered without load address (counted in proof 1, flagged) | 5120 bytes, 11 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3413 of 3422 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 19348 |
| code | 17484 |
| data | 845172 |
| padding | 12 |
| unused | 27648 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Brides of Dracula.adf:bootblock | 1 | 34 | 2 |
| logged disk load from Brides of Dracula.adf boot-block load | 1 | 94 | 3 |
| logged disk load from Brides of Dracula.adf boot-block load | 1 | 92 | 2 |
| logged disk load from Brides of Dracula.adf boot-block load | 1 | 115 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1309 | 47 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 105 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 301 | 22 |
| Brides of Dracula.adf bytes 45056-49152 (code never loaded by a reference run) | 1 | 1126 | 9 |
| Brides of Dracula.adf bytes 379904-380928 (code never loaded by a reference run) | 1 | 172 | 2 |

## Cases handled

- Brides of Dracula/Brides of Dracula.adf: custom-format (non-DOS) disk, 1704 non-empty blocks: matched against track-loaded segments
- Brides of Dracula/Brides of Dracula.adf: the boot block reads 1536 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Brides of Dracula/Brides of Dracula.adf: the boot block reads 14336 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- Brides of Dracula/Brides of Dracula.adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 724 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk02): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 82 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk03): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk03): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk03): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 257 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Brides of Dracula/Brides of Dracula.adf: bytes 45056-49152 look like code no run loaded: recovered position-independently (load address unknown)
- Brides of Dracula/Brides of Dracula.adf: bytes 379904-380928 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500-unpk02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-rs-m1500-unpk03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-rs-m1500-unpk03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-rs-m1500-unpk03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk03)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (29 bytes change between runtime segment an address (play-rs-m1500-unpk03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500-unpk03) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- Brides of Dracula/Brides of Dracula.adf: 5 logged loads cover 26624 bytes of the image
- Brides of Dracula/Brides of Dracula.adf: 9 track-loaded blocks found in recovered runtime segments and classified through them
- Brides of Dracula/Brides of Dracula.adf: blocks 5-10 (bytes 2560-5632) hold ASCII text
- Brides of Dracula/Brides of Dracula.adf: blocks 22-22 (bytes 11264-11776) outside the filesystem hold data, not code (opcode density 0.023, entropy 4.61)
- Brides of Dracula/Brides of Dracula.adf: blocks 24-85 (bytes 12288-44032) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.01)
- Brides of Dracula/Brides of Dracula.adf: blocks 112-236 (bytes 57344-121344) outside the filesystem hold data, not code (opcode density 0.003, entropy 7.12)
- Brides of Dracula/Brides of Dracula.adf: blocks 240-456 (bytes 122880-233984) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.97)
- Brides of Dracula/Brides of Dracula.adf: blocks 458-516 (bytes 234496-264704) outside the filesystem hold data, not code (opcode density 0.002, entropy 7.07)
- Brides of Dracula/Brides of Dracula.adf: blocks 521-730 (bytes 266752-374272) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.38)
- Brides of Dracula/Brides of Dracula.adf: blocks 733-735 (bytes 375296-376832) outside the filesystem hold data, not code (opcode density 0.027, entropy 4.69)
- Brides of Dracula/Brides of Dracula.adf: blocks 747-904 (bytes 382464-463360) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.18)
- Brides of Dracula/Brides of Dracula.adf: blocks 913-913 (bytes 467456-467968) outside the filesystem hold data, not code (opcode density 0.043, entropy 3.60)
- Brides of Dracula/Brides of Dracula.adf: blocks 917-1127 (bytes 469504-577536) outside the filesystem hold data, not code (opcode density 0.022, entropy 5.31)
- Brides of Dracula/Brides of Dracula.adf: blocks 1129-1129 (bytes 578048-578560) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.98)
- Brides of Dracula/Brides of Dracula.adf: blocks 1132-1590 (bytes 579584-814592) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.33)
- Brides of Dracula/Brides of Dracula.adf: blocks 1592-1639 (bytes 815104-839680) outside the filesystem hold data, not code (opcode density 0.024, entropy 5.05)
- Brides of Dracula/Brides of Dracula.adf: blocks 1650-1715 (bytes 844800-878592) hold ASCII text
- Brides of Dracula/Brides of Dracula.adf: blocks 1744-1759 (bytes 892928-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Brides of Dracula.adf:bootblock

- `initialize_dma_channels`: Configures DMA control registers and interrupt settings, initializes I/O request structures with specific command codes and memory addresses, then performs multiple I/O operations using the exec library's DoIO function to set up hardware state for boot process execution.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### logged disk load from Brides of Dracula.adf boot-block load

- `write_decrementing_global_until_wrap`: Writes a 16-bit countdown into a global variable on each pass, looping until the counter wraps back to its starting value, then returns minus one.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Brides of Dracula.adf boot-block load

- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Brides of Dracula.adf boot-block load

- `write_decrementing_global_until_wrap_2`: Writes a 16-bit countdown into a global variable on each pass, looping until the counter wraps back to its starting value, then returns minus one.
- `bk_refill_bit_buffer_3`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_3`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics_registers_2`: Configures multiple graphics hardware registers including bitplane and display settings, sets up copper lists, enables DMA channels for graphics operations, and manages color palette data through memory copying and routine calls.
- `configure_display_registers`: Sets multiple graphics hardware registers including display and bitplane configuration, then configures copper list pointers and enables DMA channels for graphics.
- `copy_color_data_blocks`: Copies word pairs between memory locations in a loop, then calls several routines to process color data and handle graphics updates.
- `initialize_graphics_sequence`: Initializes graphics parameters, performs multiple subroutine calls with different values, and manages memory addresses for graphics operations.
- `execute_graphics_operations`: Executes a series of graphics operations including memory copying, color table updates, and various timing delays using multiple subroutine calls.
- `configure_palette`: Configures color palettes by copying data between memory locations and calling graphics routines to update display settings.
- `manage_sequence`: Manages sequential operations including counter updates, data copying between memory locations, and calling various graphics routines with different parameters.
- `process_graphics_data`: Processes graphics data by copying between memory locations, updating counters, and calling graphics routines to handle display operations.
- `manage_graphics_patterns`: Sets up graphics patterns by copying data to memory locations, performs multiple blitter operations, and manages color table updates for display.
- `setup_coprocessor`: Sets up coprocessor registers and initializes graphics parameters by copying data between memory locations and calling various graphics routines.
- `frag_move_tst_beq_rts`: Short code fragment that copies 0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lsr_move_rts`: Short code fragment that shifts d0 right by 8, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then returns.
- `initialize_and_copy`: Clears two word registers, stores a long value from d0 to a fixed memory address, and calls two routines that copy memory addresses to other locations.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `update_color_tables`: Copies word pairs between memory locations, then calls several routines to process color data and handle graphics updates.
- `update_byte_pairs`: Processes 16 pairs of bytes from two memory locations, performs bitwise operations on them, and updates the values in the first location based on comparisons with the second.
- `frag_cmp_beq_tst_bne_jsr_bra_dbra_rts`: Short code fragment that compares d0 with 0, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code, then calls another routine, then loops back while counting down d0, then returns.
- `clear_and_copy_memory`: Initializes memory areas at two addresses by clearing long words, then copies data between memory locations using a loop that processes 10 bytes at a time.
- `frag_clr_move_mulu_addq_rts`: Short code fragment that clears d0, then copies a fixed memory address to d0, then multiplies d0 by 5 (unsigned), then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 6466 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `decode_and_copy_bytes`: Decodes byte sequences from input buffers and copies them to output locations, handling both direct copying and repeated byte patterns with specific bit manipulation.
- `frag_move_dbra_moveq_bra`: Short code fragment that copies d2 to the memory at a2 (advancing a2), then loops back while counting down d1, then loads 0 into d1, then jumps to another point in the code.
- `frag_move_dbra_moveq_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then copies d2 to the memory at a2 (advancing a2), then loops back while counting down d0, then loads 0 into d0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_byte_sequence`: Processes a sequence of bytes from an input buffer, copying them to an output location while handling special cases for zero and 255 values with loop counters.
- `setup_graphics_registers`: Configures multiple graphics hardware registers including bitplane and display settings, sets up copper lists, and enables DMA channels for video output.
- `copy_color_data`: Copies color values from an input buffer to graphics registers, then conditionally copies data between memory locations based on a global variable's value.
- `copy_and_process_words`: Copies word values from two memory locations to global variables, then calculates a multiplication result and stores it in another global variable.
- `fill_and_copy_memory_blocks`: Fills memory blocks with data from input buffers, handling different operations based on comparison results with specific values, and copying data to multiple destinations.
- `update_color_tables_2`: Copies word pairs between memory locations using a helper routine, then processes color data through multiple steps including copying between memory locations, updating counters, and calling graphics routines.
- `frag_move_ori`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then merges 196 into d5, then merges 4 into d5, then merges 8 into d5.
- `process_color_data`: Processes color data through multiple steps including copying between memory locations, updating counters, and calling graphics routines.
- `copy_color_tables`: Copies data between color table memory locations using a subroutine, then performs additional copy operations with different source and destination addresses.
- `copy_color_pairs`: Copies word pairs between three memory locations in sequence, then calls another routine to process color data and handle graphics updates.
- `frag_move_bra`: Short code fragment that copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 0 to d0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 1 to d0, then jumps to another point in the code.
- `update_display`: Updates display parameters by copying data between memory locations and calling various graphics initialization routines.
- `frag_cmpi_bne_adda_dbra_rts`: Short code fragment that compares the memory at a0 with 0, then branches if the last result was not zero, then adds 16 to a0, then loops back while counting down d7, then returns.
- `frag_lea_move_clr_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 3 to d1, then clears the memory at an offset from a1, then adds 16 to a1, then loops back while counting down d1, then copies 15 to a fixed memory address, then returns.
- `frag_tst_beq_btst_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests bit 5 of a fixed memory address, then calls another routine, then returns.
- `increment_counter`: Increments a counter and performs conditional operations based on comparison with another value, updating memory pointers and calling various routines.
- `initialize_memory_pointer`: Sets a memory pointer to zero, calculates an address based on input value, and stores the result in a global variable.
- `setup_and_copy_structure_data`: Processes a word value through bit manipulation to calculate an offset, then copies data from a structure to two memory locations while performing arithmetic operations.
- `handle_input_and_update_registers`: Processes input values through bitwise operations and conditional branches, updating hardware registers or memory locations based on specific bit patterns and performing arithmetic calculations.
- `process_audio_bits`: Processes bit test operations on audio registers, calls another routine when bits are not set, and sets a hardware register to enable DMA channels.
- `update_animation_state`: Updates animation state variables based on bit testing and clearing operations, then copies data from a source structure to a destination location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_btst`: Short code fragment that calls another routine (2 times in a row), then tests bit 4 of d1.
- `frag_bne_bsr_subq_bmi_dbra_rts`: Short code fragment that branches if the last result was not zero, then calls another routine, then subtracts 1 from d0, then branches if the last result was negative, then calls another routine, then loops back while counting down d0, then returns.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_and_decode_packed_data_blocks`: Saves all registers, then searches through a table pointed to by a3 for a pair of consecutive words equal to 17545, retrying up to 10 times.
- `frag_cmpa_beq_move_lsl_rts`: Short code fragment that compares a5 with an address, then branches if the last result was zero, then compares a5 with an address, then branches if the last result was zero, then copies the memory at an offset from a5 to d1, then shifts d1 left by 2, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_jsr_cmpa_beq_rts`: Short code fragment that calls another routine, then compares a3 with 94088, then branches if the last result was zero, then compares a3 with 94146, then branches if the last result was zero, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `load_chip_resources_and_exit`: Calls two initialization subroutines, stores a code-fragment address into a global variable at offset 132, sets up a stack pointer, then makes three supervisor calls to load chip memory resources (bitmap and sprite data) from fixed file offsets into chip RAM. After the third load it jumps through a vector at offset 376 in the supervisor base page, transferring control permanently.
- `frag_move`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 32767 to a fixed memory address (2 times in a row), then copies 127 to a fixed memory address, then copies 128 to a fixed memory address, then copies 127 to a fixed memory address, then copies 136 to a fixed memory address, then copies a fixed memory address to a fixed memory address.
- `frag_ori_move_rts`: Short code fragment that merges 102 into d6, then copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then copies 49194 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 32767 to a fixed memory address, then copies 136 to a fixed memory address, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies a2 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then copies 2047 to the memory at an offset from a0, then copies 34496 to the memory at an offset from a0, then returns.
- `frag_move_rte`: Short code fragment that copies 2 to a fixed memory address, then copies 1 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_graphics_state`: Stores a byte from a global variable at the address one below the pointer in a0, then copies 4500 longwords from chip memory at address a fixed address to a destination table at a fixed address in a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `iterate_grid_cells_with_wrap`: Calls a setup routine, then enters a loop that repeatedly processes 64-bit values, extracting a high-word offset from the upper half and computing a remainder against a constant of 5632 via an unsigned division call.
- `frag_divu_rts`: Short code fragment that divides d0 by 5632 (unsigned), then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (lsl.l) and then falls through into the code that follows, with no return of its own.
- `run_disk_command_loop`: Pushes d0 on the stack, stores its low byte into a global variable at offset 128 and sets the next byte at offset 129 to 1.
- `initialize_and_poll_disk_drive`: Saves d0 to a global variable and calls a command-processing routine.
- `process_disk_command_byte`: Takes a command byte in d0, masks it to the low byte, and checks bit 0 to set a direction flag in d1.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `configure_blitter_transfer_parameters`: Decrements d5 by 1 and stores it at offset 80 of the structure in a1, adds d2 to d5 and stores the result at offset 76.
- `reset_blitter_control_registers`: Moves d0 into d2, shifts d0 left by 2 bits, ORs the result with 8, and calls another subroutine.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `sum_word_table_entries`: Saves registers d0-d2 and a2 on the stack, shifts d0 right by 1 to get a loop count, then iterates that many times reading successive words from the table pointed to by a2 and accumulating them into d2.
- `blit_repeated_memory_block`: Copies a1 into a2 and calls a setup routine that returns parameters in d0 and d2.
- `frag_move_lsr_rts`: Short code fragment that copies 12 to a fixed memory address, then copies d1 to a fixed memory address, then shifts d1 right by 8, then copies d1 to a fixed memory address, then copies 13 to a fixed memory address, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d1 (2 times in a row), then tests bit 1 of d1, then branches if the last result was zero, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to d1, then copies d1 to a fixed memory address, then returns.
- `frag_move_btst_bne_rts`: Short code fragment that copies a fixed memory address to d1, then tests bit 5 of d1, then branches if the last result was not zero, then returns.
- `frag_move_nop_rts`: Short code fragment that copies a fixed memory address to d1, then copies 249 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies d1 to a fixed memory address, then returns.
- `frag_move_andi_nop_bra`: Short code fragment that copies 255 to a fixed memory address, then copies a fixed memory address to d1, then masks d1 with 127, then copies 121 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies d1 to a fixed memory address, then jumps to another point in the code.
- `pulse_cia_port_b_control_lines`: Reads a 16-bit global variable into d1, masks it with 127, sets bit 1, and writes the result to CIAB_PRB at a fixed address.
- `pulse_cia_port_b_inverse_lines`: Reads the same 16-bit global variable into d1, masks with 127, clears bit 1, and writes to CIAB_PRB at a fixed address.
- `frag_move_bsr_rts`: Short code fragment that copies 3072 to d1, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies 13824 to d1, then calls another routine (2 times in a row), then returns.

### Brides of Dracula.adf bytes 45056-49152 (code never loaded by a reference run)

- `setup_hardware_and_interrupts`: Sets up hardware registers including interrupt control, color settings, and memory mapping, then performs a series of operations involving keyboard input and system state management.
- `frag_move_not_lea_lsl_bsr_addq_lsr`: Short code fragment that copies a fixed memory address to d3, then inverts d3, then copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then shifts d3 left by 1, then calls another routine, then copies a fixed memory address to d0, then adds 1 to a0, then shifts d3 right by 1.
- `calculate_and_store_byte`: Performs bitwise calculations on register values to generate a byte result, then stores this value in memory using a pointer address.
- `lookup_byte_value`: Iterates through a byte array and performs conditional operations based on byte values, then returns a lookup result from another array using calculated offset.
- `process_sprite_dma`: Reads sprite data from a global table, calculates DMA transfer parameters including address and count values, writes these to hardware registers for DMA setup, and then calls another routine to finalize the DMA configuration.
- `setup_sprite_data`: Calculates and stores sprite position and attribute data from register values and global variables, then calls another routine to process DMA operations.
- `initialize_render_state`: Sets up rendering state data including position coordinates, color values, and pointer addresses, then performs multiple iterations of DMA processing with incrementing pointers.
- `wait_for_dma_ready`: Waits for DMA to become ready by continuously checking a hardware register bit until it clears, then returns immediately.
- `loop_counter_decrement`: Performs a simple decrement loop operation on a register value, executing the loop three times before returning.

### Brides of Dracula.adf bytes 379904-380928 (code never loaded by a reference run)

- `initialize_graphics_registers`: Copies data to graphics registers and configures display parameters including border colors, bitplane settings, and DMA control registers.
- `copy_sprite_data_to_display_buffers`: Copies sprite pixel data from a source buffer pointed to by a0 into one or two destination buffers at chip RAM address an address, depending on the display mode value in d6.
