# Game 3449 (dragonstone (1994)(core design)(m3)(disk 1 of 4)[cr hlm]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03449). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3646880 top-level bytes in 35 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 19 of 19 units identical (bytes and relocations), 108 raw-word lines |
| Functions named and described | pass, 378 of 378 named (0 author symbols), 378 of 378 described (88 by rule, 226 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5055 of 5055 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 157156 bytes, 47 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9500 of 9502 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2766 |
| code | 28228 |
| data | 3424391 |
| padding | 7 |
| unused | 191488 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf:bootblock | 1 | 32 | 2 |
| Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:bootblock | 1 | 21 | 2 |
| Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:bootblock | 1 | 21 | 2 |
| Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:bootblock | 1 | 21 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 452 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 415 | 23 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 346 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 748 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 608 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 207 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1212 | 51 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2024 | 100 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1806 | 65 |
| Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:blocks 2-1685 (bytes 1024-863232)#unpacked (raw code file, load address unknown) | 1 | 573 | 17 |
| Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:blocks 2-1563 (bytes 1024-800768)#unpacked (raw code file, load address unknown) | 1 | 482 | 15 |
| Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:blocks 2-991 (bytes 1024-507904)#unpacked (raw code file, load address unknown) | 1 | 493 | 15 |

## Cases handled

- dragonstone (1994)(core design)(m3)(disk 1 of 5)[cr hlm]/Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- dragonstone (1994)(core)(m3)(disk 2 of 4)/Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf: custom-format (non-DOS) disk, 1684 non-empty blocks: matched against track-loaded segments
- dragonstone (1994)(core)(m3)(disk 3 of 4)/Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf: custom-format (non-DOS) disk, 1562 non-empty blocks: matched against track-loaded segments
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf: custom-format (non-DOS) disk, 1672 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-deep-routesrp): 422 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk02): 371 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk02): 322 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk02): 682 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk02): 341 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp): 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp-unpk00): 1025 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp): 1065 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-routesrp): 787 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (53 bytes change between runtime segment an address (play-deep-routesrp-unpk02) and runtime segment an address (play-deep-routesrp-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (53 bytes change between runtime segment an address (play-deep-routesrp-unpk00) and runtime segment an address (play-deep-routesrp-unpk02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-deep-routesrp-unpk02) and runtime segment an address (play-deep-routesrp)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address (play-deep-routesrp) and runtime segment an address (play-deep-routesrp-unpk02)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-deep-routesrp-unpk02) and runtime segment an address (play-deep-routesrp)): both forms recovered; writer: not identified statically (indirect store)
- dragonstone (1994)(core design)(m3)(disk 1 of 5)[cr hlm]/Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf: blocks 2-992 (bytes 1024-508416) hold 6 packed streams (C: Compact, RNC1: Rob Northen RNC1 Compressor) found by scanning, 96% of the bytes
- dragonstone (1994)(core design)(m3)(disk 1 of 5)[cr hlm]/Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf: blocks 1069-1759 (bytes 547328-901120) hold 9 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 94% of the bytes
- dragonstone (1994)(core)(m3)(disk 2 of 4)/Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf: blocks 2-1685 (bytes 1024-863232) hold a RNC1: Rob Northen RNC1 Compressor stream (862208 -> 53582 bytes)
- dragonstone (1994)(core)(m3)(disk 2 of 4)/Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:blocks 2-1685 (bytes 1024-863232)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dragonstone (1994)(core)(m3)(disk 3 of 4)/Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf: blocks 2-1563 (bytes 1024-800768) hold a RNC1: Rob Northen RNC1 Compressor stream (799744 -> 46894 bytes)
- dragonstone (1994)(core)(m3)(disk 3 of 4)/Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:blocks 2-1563 (bytes 1024-800768)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf: blocks 2-991 (bytes 1024-507904) hold a RNC1: Rob Northen RNC1 Compressor stream (506880 -> 56680 bytes)
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:blocks 2-991 (bytes 1024-507904)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dragonstone (1994)(core)(m3)(disk 4 of 4)/Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf: blocks 1078-1759 (bytes 551936-901120) hold a RNC1: Rob Northen RNC1 Compressor stream (349184 -> 67840 bytes)
- 3 never-loaded region(s), 157156 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 7 packed track region(s), 29696 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dragonstone (1994)(Core Design)(M3)(Disk 1 of 5)[cr HLM].adf:bootblock

- `boot_entry_point`: Sets up initial register state, stores address in memory, executes a trap instruction, and handles conditional branching based on carry flag status.
- `initialize_coprocessor`: Sets up coprocessor registers with specific values, enables DMA and interrupts, and performs data copying and XOR operations before calling another routine.

### Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:bootblock

- `frag_lea_move_trap_addi_btst_subq_bgt`: Short code fragment that loads the address of a location in the code into a6, then copies a6 to a fixed memory address, then raises software trap 0, then adds 31493 to d1, then tests bit d2 of the memory at an offset from a1, then tests bit d4 of the memory at a2, then tests bit d2 of d2, then subtracts 4 from the memory at a6, then branches if the comparison was greater.
- `reset_custom_and_copy_boot_data`: Writes the value 32767 to four Custom chip registers (DMACON, INTENA, INTREQ, ADKCON) at offsets 150, 154, 156, and 158 from the Custom base in a6.

### Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:bootblock

- `boot_block_entry_loader`: Loads a PC-relative address into a6, stores it at absolute address 128, executes a supervisor trap to call the Kickstart reset routine, then tests bits in registers and memory locations before decrementing a byte at a6 and branching back if greater than zero.
- `reset_custom_and_copy_boot_data_2`: Writes the value 32767 to four Custom chip registers (DMACON, INTENA, INTREQ, ADKCON) at offsets 150, 154, 156, and 158 from the Custom base in a6.

### Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:bootblock

- `boot_block_entry_loader_2`: Loads a PC-relative address into a6, stores it at absolute address 128, executes a supervisor trap to call the Kickstart reset routine, then tests bits in registers and memory locations before decrementing a byte at a6 and branching back if greater than zero.
- `disable_dma_and_copy_block`: Writes 32767 to DMACON, INTENA, INTREQ and ADKCON to disable all DMA channels and interrupts, then copies 1024 bytes from a source table to the chip memory at address a fixed address using a byte-by-byte loop with DBRA on D7, and finally jumps to an address in the copied region.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_scroll_mode_handler`: Saves all registers, writes a value to the COLOR00 hardware register, then loads a data table pointer into a5 and the custom chip base into a6.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_lea_bsr_move_rte`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of a fixed memory address into a6, then calls another routine, then copies 16 to the memory at an offset from a6, then restores saved registers from the stack, then returns from the exception.
- `wait_vbg`: Short code fragment that copies 32 to the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then returns.
- `load_level_data_and_init`: Copies a 28-byte header record from the source in a0 into the structure at a5, then loads two 16-by-7 and 16-by-10 lookup tables via a subroutine.
- `frag_movem_bsr_tst_bne_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then tests d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_movem_lea_moveq_move_muls_adda_tst`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then multiplies d0 by 41 (signed), then adds d0 to a0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then copies 68 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies 49 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_movem_move_bra_2`: Short code fragment that saves registers on the stack, then copies 50 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_movem_move_bra_3`: Short code fragment that saves registers on the stack, then copies 51 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `check_flag_and_call_display_helper`: Indexes into a table using the first byte of the structure in a5 multiplied by 41, tests a flag byte at that location; if nonzero it sets a global byte to 68 decimal and calls another routine with a data address, then calls a display-update helper in a loop until a condition check returns nonzero.
- `scatter_bytes_to_strided_rows`: Reads a character byte from the string in a0, subtracts 32, multiplies by 24 to index into a global table, then copies 24 bytes from that table entry into the destination buffer in a1 with a stride of 40 bytes between each byte.
- `scatter_words_to_strided_rows`: Reads a character byte from the string in a0, subtracts 32, multiplies by 96 to index into a global table, then copies 48 words from that table entry into the destination buffer in a1 with a stride of 40 bytes between each word.
- `increment_record_index_forward`: Increments the 16-bit word at offset 26 in the structure pointed to by a5, then calls another routine to copy record fields.
- `decrement_record_index_backward`: Decrements the 16-bit word at offset 26 in the structure pointed to by a5, then calls another routine to copy record fields.
- `copy_record_fields_to_globals`: Computes an offset from a global index multiplied by 20, adds it to a base at offset 252 in a5, then copies 5 consecutive 16-bit words into two separate global tables via post-increment pointers.
- `increment_second_index_forward`: Increments the 16-bit word at offset 22 in the structure pointed to by a5, then calls another routine that duplicates word pairs into two tables.
- `decrement_second_index_backward`: Decrements the 16-bit word at offset 22 in the structure pointed to by a5, then calls another routine that duplicates word pairs into two tables.
- `duplicate_word_pairs_to_tables`: Uses a global index at offset 22 in a5 multiplied by 14 to locate source data starting at offset 28 in a5, then copies 6 words into two destination tables spaced 4 bytes apart each iteration, writing each word to both destinations.
- `increment_third_index_forward`: Increments the 16-bit word at offset 24 in the structure pointed to by a5, then calls another routine that copies six words from a table into a single destination.
- `decrement_third_index_backward`: Decrements the 16-bit word at offset 24 in the structure pointed to by a5, then calls another routine that copies six words from a table into a single destination.
- `copy_words_to_single_table`: Reads a global index from offset 24 of a5, multiplies by 14, adds it to the base at offset 28 in a5 to find source data, then copies 6 consecutive words into a single destination table advancing by 4 bytes per iteration.
- `interpolate_nibble_planes_between`: For each of d1 rows and d0 steps, linearly interpolates three 4-bit nibble planes (bits 8-11, 4-7, and 0-3) between source values at a1 and a2, writing the blended result into the bitmap pointed to by a0 with a row stride of d1 times 2 bytes.
- `advance_scroll_and_update_position`: Increments a global frame counter, computes two look-up indices offset by 4 and -6 from another global, averages their values from a table to derive a position scaled by 36 plus a base constant, stores it as two 16-bit halves into a coordinate pair repeated twice.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clears_chip_registers_and_calls_init`: Clears 138 bytes of a global table, optionally fills all sixteen color registers with descending values when a parameter exceeds two, then disables DMA and interrupts by writing to DMACON and INTENA, clears the sixteen color registers again, and calls an initialization routine.
- `initialize_display_and_coprocessor`: Disables DMA and interrupts by writing to DMACON and INTENA with bit 15 clear, then calls several subroutines to build display lists, clear color registers, scale nibbles, read joystick flags, and compute table addresses.
- `write_word_pairs_with_stride`: Loops d6 times writing pairs of 16-bit values (a counter from d7 and two halves of d0) into the buffer at a0, advancing d7 by 2 or 6 depending on which code path is reached, and incrementing d0 by d5 each iteration.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 384 to d1, then copies d1 to the memory at a0 (advancing a0), then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 2 to d1, then loops back while counting down d7, then returns.
- `build_display_list_buffer`: Stores a pointer to a fixed address into a global variable, then calls another routine to copy 32 words from a source table.
- `frag_btst_beq_movem_addq_jsr_move_rte`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to the memory at an offset from a6, then copies 32 to the memory at an offset from a6, then copies 8448 to the status register, then returns.
- `frag_lea_cmpa_beq_clr_bra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then compares a0 with a1, then branches if the last result was zero, then clears the memory at a0 (advancing a0), then jumps to another point in the code, then returns.
- `clear_colors_and_sprite_data`: Writes 432 to the DMACON register at custom offset 150 with bit 15 set to enable DMA, then zeroes all 32 color registers starting at COLOR00 (offset 384), and finally clears 8 longwords of sprite data starting at offset 324.
- `scale_nibbles_by_multiplier`: For each of d6 iterations, reads a word from a0 and scales its three 4-bit nibble planes by the multiplier in d2: if d2 is zero the result is zero, if d2 is 16 the source passes through unchanged, otherwise each nibble is multiplied by d2 then shifted right by 4.
- `scale_nibbles_forward_pass`: Clears a global flag, then if it is zero sets multiplier to 0 and calls the nibble-scaling routine on 31 words from the buffer in a4 into a fixed table.
- `scale_nibbles_reverse_pass`: Clears a global flag, then if it is zero sets multiplier to 16 and calls the nibble-scaling routine on 31 words from the buffer in a4 into a fixed table.
- `frag_lea_movea_addq_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then adds 2 to a1, then loads 31 into d7, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `read_joystick_direction_flags`: Reads a 16-bit joystick direction word from offset 12 of the structure in a6 and tests bit 7 of CIAA_PRA; if that bit is clear, stores one into a global flag, otherwise skips it.
- `parse_text_command_stream`: Reads two bytes from the buffer in a0 into consecutive global word variables as coordinates, then loops reading command bytes: byte 0 terminates, byte 13 (decimal) restarts parsing from the beginning, and any other byte is passed to a character-copying subroutine before incrementing the first coordinate.
- `copy_char_rows_to_bitplane_buffer`: Subtracts 32 from d0 as a character code index; if non-negative, computes a destination in a chip-RAM buffer using two global offsets and copies 7 rows of 5 bytes each from a font table at 661c8 into five separate bitplane regions spaced 10240 bytes apart, advancing both source and destination by 40 bytes per row.
- `frag_lea_move_lsl_movea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls another routine, then returns.
- `select_and_process_text_entry`: Loads the address of a table, reads a global index shifted left by 3, tests a global flag; if the flag is zero it uses the base pointer directly, otherwise it adds an offset of 4 to select a different entry, then calls another routine with the resulting pointer.
- `clear_buffer_write_headers`: Clears 528 longwords at a fixed memory address using a loop with counter 527, calls an initialization routine, then writes four header records of 528 bytes each by calling a header-encoding subroutine with d1 set to negative 16 and d3 set to 8.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of the memory at an offset from a0 into a1, then loads the address of a fixed memory address into a2, then calls another routine, then does the same 4 steps again, then returns.
- `copy_byte_pairs_from_stride_table`: Loops eight times, copying a byte from offset 0 of the structure in a2 to the buffer at a0 and a byte from offset 1280 to offset 2 of that buffer, then copying a byte from offset 2560 of a2 to the buffer at a1 and a byte from offset 3840 to offset 2 of that buffer.
- `encode_four_byte_header_record`: Adds 128 to d1 and 44 to d2, then writes up to four bytes into the buffer at a1: the low byte of d2, the value of d1 shifted right by one, the sum of d3 and d2, and a flag byte with bit 7 set plus bits derived from whether each addition exceeded 255.
- `compute_indexed_table_address`: Loads a base address into a4, then adds a global word value shifted left by 4 and another global word value shifted left by 2 to form an index.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words`: This range contains fifteen sixteen-bit data words whose values decode as ori.b #0 to various data registers, each of which is a no-op; it is most likely a data table referenced by address from other code rather than executable routine logic.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movem_rts`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then restores saved registers from the stack, then copies the memory at a1 to the memory at an offset from a1, then returns.
- `advance_pointer_through_buffer`: Calls another routine twice in sequence, then increments a global variable by 6 and returns.
- `decrement_countdown_timer_state`: Tests a global word counter; if nonzero it decrements it and returns.
- `reset_state_and_enter_main_loop`: Clears several global variables to zero, calls three helper routines, stores a pointer into a global address field and writes a word value of 34784 at offset 150 of the hardware register block in a6, sets additional globals, calls four more helpers, then enters an infinite loop that repeatedly waits on the custom display registers.
- `initialize_linked_structure_fields`: Stores a pointer to a global variable into a global address field, calls another routine twice, then writes eight long words into a buffer returned in a0: four copies of a global address, two large constant addresses, another global address, and a constant with offset 32.
- `update_animation_frame_and_blit`: Manages a bidirectional global counter: if zero it increments (wrapping past 8), otherwise it decrements and calls another routine when reaching zero.
- `clear_buffer_and_reset_counters`: Loops 528 times writing zero as a long word into consecutive addresses starting from a global base, clearing a block of memory.
- `advance_block_with_wraparound`: Decrements a global countdown; when it reaches zero, increments a block index and looks up a four-byte entry in a table indexed by that value.
- `copy_block_to_scratch_buffer`: Computes a source address by multiplying the 16-bit value in d0 by 2048 and adding it to a base table, then copies eight blocks of 256 longwords each (with an extra 8-byte gap between blocks) from that source into a fixed destination buffer at a fixed address using unrolled post-increment moves.
- `initialize_display_resources_2`: Calls several initialization sub-routines in sequence, then writes configuration values including 50 decimal into a global word, stores a pointer at offset 128 of the structure in a6, and sets a two-byte value to 34752 at offset 150.
- `initialize_display_resources`: Calls another routine twice, then writes a block of eight longwords into a buffer containing self-references to a global variable and constants such as a fixed address, a fixed address, and a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_move`: Short code fragment that calls another routine, then copies d0 to the memory just below a4 (moving a4 down) (2 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_blitter_control_words`: Writes pairs of 32-bit control words and pointers into a buffer pointed to by a0, setting color values such as an address and an address alongside global addresses.
- `copy_sprite_pixel_data`: Takes a row index in d0 and column index in d1, computes source and destination pointers from two global tables using 40-byte stride arithmetic.
- `advance_animation_frame_counter`: Increments a global frame counter at offset 6f0ee; when it exceeds 4 the counter resets to zero and increments another global state variable at offset 6f0ec.
- `frag_lea_move_clr_subq_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 51456 to d0, then clears the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `initialize_secondary_display_block`: Calls another routine, then writes eight longwords into a buffer containing global-variable references and constants including a fixed address, a fixed address, and a fixed address.
- `copy_wide_sprite_pixel_data`: Takes a column index in d0 and row index in d1, with a sub-index in d2.
- `clear_buffer_and_call_helpers`: Clears 528 consecutive bytes starting at a global variable address by writing zero in a loop.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads the address of the memory at an offset from a1 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `copy_interleaved_word_pairs`: Loops 32 times copying four words per iteration from source pointer a0 to two destination pointers: the first and third words go to a1 at offsets 0 and 2, while the second and fourth words (at source offsets 128 and 192) go to a2 at offsets 0 and 2.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of the memory at an offset from a0 into a1, then copies an address to d0, then copies d0 to the memory at a0, then copies d0 to the memory at a1, then returns.
- `cycle_through_four_phases`: Increments a global counter at offset 6f112 and masks it with 3, cycling through values 0 to 3.
- `frag_tst_bne_move_or_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then merges a fixed memory address into d0, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `copy_byte_to_scroll_buffer`: Checks a global flag; if nonzero, clears it, computes an offset by shifting a global word left by 3 and adding another global, copies one byte from a source table to a scroll buffer indexed by a counter.
- `frag_tst_bne_beq_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `decrement_countdown_timer`: Tests a global word at offset 6f136; if zero it clears that variable.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_cmpi_beq_addq_rts`: Short code fragment that compares a fixed memory address with 19, then branches if the last result was zero, then adds 1 to a fixed memory address, then returns.
- `frag_lea_move_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then copies 45 to an indexed entry from a0, then calls another routine, then jumps to another point in the code.
- `initialize_display_and_enter_loop`: Calls three helper routines to clear buffers and initialize structures, zeroes multiple global variables, sets a global byte to 128 decimal and another to 212 decimal, clears more globals, calls two additional helpers, stores a pointer into a global address field and writes the word value 34784 at offset 150 of the hardware register block in a6, then enters an infinite loop.
- `render_character_grid_from_text`: Fills eight bytes at a global address with spaces (32 decimal) and a null terminator, then loops over six rows of character data.
- `update_scroll_position_counters`: Checks multiple global flags and counters to decide scroll direction.
- `call_two_subroutines_sequentially`: Calls another routine twice in sequence and then returns, serving as a simple wrapper that invokes two operations one after the other.
- `process_text_input_buffer`: Checks two global flags and a mode variable, then computes an index from two globals by shifting one left by 2 and adding the other; if the index equals 26 it backspaces over trailing space characters in a text buffer at offset 342 of a global structure, and if the index equals 27 it checks whether the first character is a space before setting a flag.
- `copy_tile_block_rows`: Copies a grid of 4 rows by 16 chunks of 40 bytes each (640-byte row stride) from a source table to a destination computed by multiplying d0 by 40 and adding it to a base address.
- `frag_move_moveq_beq_bsr_addq_bra_rts`: Short code fragment that copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then adds 1 to a fixed memory address, then jumps to another point in the code, then returns.
- `blend_tile_graphics_planes`: For each of 7 rows, combines five bitplane bytes spaced 1280 bytes apart from a source pattern table with corresponding destination bytes at offsets 0, 10240, 20480, 30720, and 40960 by OR-ing the source bits into the destination after clearing them with an inverted mask formed from the same five source bytes.
- `copy_and_expand_data_block`: Reads a size value from offset 8 of the structure in a0, adds 50 to it, divides by 4, subtracts 1 to get a loop count, then copies that many longwords from the source at a0 to the destination in a1 using a dbra loop.
- `decompress_imp_bitstream`: Writes a four-byte magic sentinel into the header buffer pointed to by a0, then checks it and branches to an error return if the check fails.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_and_data_tables`: Stores a pointer to a data block in a global variable, builds a table of 32 pointers spaced 30 bytes apart, scans 128 entries at offset 952 to find the maximum byte value, then initializes 30 entries by clearing longs and storing pointers.
- `frag_moveq_lea_move_rts`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0 (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `increment_counter_check_flag`: Increments a byte counter at a global address by one, then compares it against a threshold byte loaded from a nearby global location; if the counter has not exceeded the threshold, returns early.
- `initialize_audio_channels`: Initializes four audio channels by calling an initialization subroutine for each channel, passing hardware register addresses at consecutive 16-byte offsets starting from a base address in a5 and corresponding descriptor pointers in a6.
- `initialize_audio_channel_entry`: Initializes an audio channel entry pointed to by a6 by loading sample data from a descriptor table indexed via a3, computing playback parameters including length and loop offsets, then searches a global threshold table using a 12-bit index to set the channel's period value.
- `update_scroll_position_by_mode`: Reads a mode nibble at offset 3 of the structure in a6 and updates a 16-bit scroll position at offset 4 using different logic per mode, including table-based lookup with a search loop, clamped addition or subtraction against boundary constants, and direction-dependent stepping.
- `find_scroll_threshold_entry`: Reads a 12-bit value from offset 0 of the structure in a6, then searches a table indexed by the byte at offset 18 (multiplied by 74) for the first entry greater than that value.
- `compute_scroll_offset_and_advance_2`: Reads a pending delta from offset 24 of the structure in a6 and adds or subtracts it from the current scroll position at offset 16 depending on the sign flag at offset 22, clamping the result to the pending value and clearing the pending field when bounds are reached.
- `compute_scroll_offset_and_advance`: Computes a scroll offset delta by selecting a base value from a lookup table or deriving it from a shifted index with sign-dependent negation, scales it by a nibble factor from the structure at offset 26, adds the result to the word at offset 16 of the structure in a6, and stores the sum into the word at offset 6 of the structure in a5.
- `adjust_offset_from_structure_byte`: Reads a byte at offset 3 of the structure in a6 into d0; if it is zero the routine returns immediately.
- `adjust_offset_value`: Writes a word to an offset in a structure and returns, or performs arithmetic on a byte in a structure based on a nibble in another byte and stores the result in a structure.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_moveq_move_cmp_bls_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then loads 64 into d0, then copies d0 to the memory at an offset from a6, then copies d0 to the memory at an offset from a5, then returns.
- `compute_packed_nibble_index`: Reads a byte at offset 3 of the structure in a6, splits it into upper and lower nibbles, multiplies the upper nibble by 10, adds the lower nibble, and compares the sum against 63.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_st_rts_move_beq_clr`: Short code fragment that sets a fixed memory address to all ones, then returns, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `dispatch_structure_command_byte`: Reads a command nibble from offset 1 of the structure in a6 and dispatches on it, handling values 9 through 14 with distinct actions including writing to a global variable, updating sub-fields at offsets within the structure, toggling bit 1 of CIAA_PRA for joystick fire-button control, and calling another routine.
- `update_pointer_based_on_flag`: The routine checks a high bit in a structure field; if set, it clears the field, adjusts a pointer based on a table lookup and offset, and negates the byte at the new pointer location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_move_lea_movea_jmp`: Short code fragment that calls another routine (2 times in a row), then copies the memory at an offset from a5 to a fixed memory address, then loads the address of a location in the code into a0, then copies a location in the code to a1, then jumps to the address in a1.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `wait_vbg_2`: Short code fragment that copies 32 to the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then returns.
- `refresh_palette_and_poll_joystick`: Clears a 976-word palette buffer, generates a 16-by-61 interpolated color grid into it, then copies selected words from the generated grid into four separate destination buffers with stride 4.
- `initialize_color_grid_and_fill_rows`: Clears a 256-entry longword table at offset 718 of the data segment, calls an interpolation routine with a 32-by-16 grid and two other tables, then calls another routine to fill a 32-row by 16-column structure.
- `initialize_and_call_subroutines`: Stores a 32-bit constant into a global variable, then makes five sequential calls to other routines before returning the original stack argument.
- `walk_pointer_table_adding_base`: Reads signed words from a table pointed to by a1, using each non-negative word as a doubled offset to advance pointer a0 into a nested structure.
- `interpolate_color_nibble_grid`: Clears a grid of words (d0 columns by d1 rows) in the buffer at a0, then for each row pair interpolates three 4-bit color channels (bits 8-11, 4-7, and 0-3) from source values at a1 toward target values at a2 across d0-1 steps using signed division.
- `load_sound_from_table_entry`: Saves all registers, then indexes a table by multiplying d0 by 6 to select a 6-byte entry.
- `probe_four_slots_set_flags`: Tests whether d0 equals 30; if not, sets bit 1 in the byte at a5.
- `match_entry_against_active_slots`: Loads two longwords from a table indexed by d0 shifted left by 5, then tests bits 0 through 3 of the byte at a5.
- `poll_until_flag_cleared_with_delay`: Calls another routine with two table pointers and a flag value of 32768, then checks whether the return value equals 34 or negative one.
- `decode_intro_index_table`: The routine calculates an index from input registers using division and modulo arithmetic, then iterates through a table to accumulate a result while checking global flags.
- `validate_and_load_disk_sector`: Loops twice, writing magic values into a 1024-byte buffer at offset 1024 of a base pointer, then calls subroutines to validate and process data blocks indexed by a counter multiplied by 1088.
- `poll_flag_update_custom_regs`: The routine writes a constant to memory derived from a register and conditionally calls another routine.
- `initialize_display_page_entries`: Loops 11 times over a display buffer at offset 1024 from a0, writing the constant a fixed address to each entry's first longword.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_data_block_with_validation`: Loads a base structure from a frame variable, indexes into it using a counter multiplied by 1088, calls several subroutines to check flags and compare values against fields stored in the frame.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `extract_high_byte_pair`: Calls another routine to get a 32-bit value from the structure at offset 8 of a5, splits its bytes into the low word, the second byte and the upper word fields in d1 to d3, and sets the condition codes from comparing the upper byte to 255.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_pattern`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `decode_512_byte_sector_3dgalax`: Combines alternating bits from two source halves separated by 512 bytes into 128 destination longwords while preserving d0 through d3 and a0 through a2.
- `loop_clear_flag_bitwise_mix`: Derives a loop count from d0 shifted right by two, calls two routines on each pass until the counter wraps past zero, calls the same two routines once more, and returns with d0 and d1 unchanged.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `poll_disk_status_and_clear_interrupts`: Calls a subroutine with address 2436 in the Custom chip registers, then tests bit 1 of the DSKBYT register at offset 31.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `update_table_entry_with_step_delay`: Reads a word from a global table using an index stored at offset negative 36 of a6, conditionally calls another routine if the value is negative, then computes the absolute difference between d2 and the table entry (both shifted right by 1).
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `pulse_ciab_port_b_bit_zero`: Calls a subroutine that reads CIAB_PRB and builds a byte in d0.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `mask_input_byte`: Builds a byte from the CIAB port B register, clears one bit selected by a word stored 36 bytes before a6, optionally clears bit 2 when a table entry is odd, and returns that byte combined with the high word of d0 and the low word of d1.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `decompress_huffman_data_stream`: Validates a magic signature, then performs Huffman decompression by traversing a tree structure to reconstruct bytes from a bitstream.
- `parse_bit_table`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `build_huffman_tree_nodes`: Iterates over a buffer to match bytes against a running value, writing masks, shifted values, and node properties into a destination array to build a tree structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_level_state`: Loads initial resources, configures hardware interrupt and DMA registers, sets exception vector handlers, initializes level data fields including clearing arrays at offsets 650 and 660, then loads additional level resources in a loop indexed by a counter at offset 96 until a table entry is zero or negative.
- `load_single_resource_block`: Saves all registers, calls an external routine, stores the constant 2100 at offset 128 of the structure in a6 and the returned word at offset 136.
- `load_two_resource_blocks`: Saves all registers, calls an external routine, stores the constant 2100 at offset 128 of the structure in a6 and the returned word at offset 136.
- `load_level_resources_and_init`: Loads multiple resource files by index into separate buffers using lookup, decompression, and copy routines, populating a global structure with map data from offsets 30 through 46 of the state in a5.
- `initialize_level_resources_and_state`: Calls load level resources, processes slots with delay, sets level digit and expands map, copies reversed words to buffer, and decompresses Huffman data stream.
- `apply_offset_table_to_buffer`: Walks a signed-offset table from a1, using negative entries as relative pointer adjustments into the data buffer at a0 and non-negative entries (except the -32768 sentinel) as values added in-place to the longword at the current buffer position.
- `probe_four_channels_set_byte_flags`: Calls another routine four times sequentially with arguments 0 through 3.
- `lookup_entry_and_load_resource`: Saves registers, indexes a table by multiplying d0 by 6 to select a 6-byte entry, reads a word and passes it to a validation routine; if the result is non-negative, stores it at offset 132 of the structure in a5, reads two more words as parameters, sets d3 to 32768, loads an external table address into a1, calls a loading routine, and returns zero.
- `process_four_slots_and_delay`: Looks up two longword values from a table indexed by the input in d0, then calls a slot-checking routine four times with indices 0 through 3.
- `check_single_slot_and_verify_coordinates`: Tests whether the bit indexed by d0 is set in the byte at offset 130 of a5; if not, it returns.
- `process_four_slots_return_complement`: Saves the input index from d0 into d3, looks up two longword values from a table indexed by that value, and calls a slot-checking routine four times with indices 0 through 3.
- `check_slot_verify_and_return_index`: Tests whether the bit indexed by d0 is set in the byte at offset 130 of a5; if not, it returns.
- `retry_lookup_with_delay_loop`: Calls a table-lookup routine with two global table pointers and a sentinel value, then checks whether the result is 34 or -1.
- `clear_and_expand_tile_map_data`: Clears 118 words in a global buffer, calls a decompression routine to fill a second buffer from a compressed source table, then reads a byte at offset 6 of the structure in a5 multiplied by 41 to index into a record.
- `set_level_digit_and_expand_map`: Adds 49 to d0 and stores the result at offsets 26, 72, and 102 of a global structure, then performs the same clear-118-words, decompress, character-cell expansion (39 rows by 23 bytes with stride 40), and 15-block word copy as a companion routine.
- `copy_reversed_words_to_buffer`: Calls an external routine to advance a source pointer, then copies seven 16-bit words in reverse order (from offset 24 down to 0) from the end of a global buffer into a destination area at a fixed address.
- `decode_intro_index_table_2`: The routine calculates an index from input registers using division and modulo arithmetic, then iterates through a table to accumulate a result while checking global flags.
- `retry_sector_read_with_validation`: Loops up to three times, each iteration clearing counters at offsets -4, -6, and -8 from a6, then checks CIAA_PRA bit 2 for disk readiness.
- `poll_flag_update_custom_regs_2`: The routine writes a constant to memory derived from a register and conditionally calls another routine.
- `initialize_display_buffer_blocks`: Writes the constant a fixed address eight bytes past offset 1024 of the structure in a0, then loops 11 times calling helper routines to compute a value, process a block with a counter of 40, and advance through successive blocks spaced 16 bytes apart.
- `retry_disk_read_with_sector_validation`: Loops up to 10 times, each iteration calling a DMA read routine for 64 bytes from the address at offset 6 of a5, then checks disk status.
- `validate_and_update_disk_sector`: Computes an address into a structure by multiplying a counter at offset minus 8 from a6 by 1088 and adding it to a base pointer, then performs a series of validation checks including slot status, coordinate bounds against values stored at offsets minus 16 and minus 14 from a6, and a bit test.
- `frag_move_sub_mulu_rts_2`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts_2`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `extract_high_byte_pair_2`: Calls another routine to get a 32-bit value from the structure at offset 8 of a5, splits its bytes into the low word, the second byte and the upper word fields in d1 to d3, and sets the condition codes from comparing the upper byte to 255.
- `frag_move_andi_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi_2`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_pattern_2`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `decode_512_byte_sector_3dgalax_2`: Combines alternating bits from two source halves separated by 512 bytes into 128 destination longwords while preserving d0 through d3 and a0 through a2.
- `loop_clear_flag_bitwise_mix_2`: Derives a loop count from d0 shifted right by two, calls two routines on each pass until the counter wraps past zero, calls the same two routines once more, and returns with d0 and d1 unchanged.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_2`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `bitwise_mix_store_word_2`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read_2`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `poll_disk_drive_status`: Calls a hardware helper to access the disk subsystem, then tests bit 1 of the Custom chip's DSKBYT register at offset 31.
- `frag_move_tst_bpl_moveq_2`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `update_table_entry_with_step_loop`: Reads a word from a global table indexed by the value at offset -36 in a6, conditionally calls another routine if the value is negative, computes the absolute difference between the input register d2 and the stored value (both shifted right by 1), then loops that many times calling a third routine with d0 set to 3 as a step parameter.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra_2`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `pulse_ciab_port_b_bit_zero_2`: Calls a routine that reads CIAB port B and returns a byte in d0 with status in d1.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `mask_input_byte_2`: Builds a byte from the CIAB port B register, clears one bit selected by a word stored 36 bytes before a6, optionally clears bit 2 when a table entry is odd, and returns that byte combined with the high word of d0 and the low word of d1.
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_2`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `decompress_huffman_data_stream_2`: Validates a magic signature, then performs Huffman decompression by traversing a tree structure to reconstruct bytes from a bitstream.
- `parse_bit_table_2`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `frag_and_sub_bge_bsr_lsr_rts_2`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream_2`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts_2`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `build_huffman_tree_nodes_2`: Iterates over a buffer to match bytes against a running value, writing masks, shifted values, and node properties into a destination array to build a tree structure.
- `read_tile_map_cell_attributes`: Computes a map coordinate from two 16-bit values at offsets 180 and 182 of the structure in a5 (each shifted right by 4, combined with a multiplier at offset 454), reads a 16-bit word from a tile table, extracts bits 8-10 as a cell type.
- `frag_rol_andi_bne_move_movem_rts`: Short code fragment that rotates d1 left by 5, then masks d1 with 31, then branches if the last result was not zero, then copies 0 to the memory at an offset from a6, then copies 8 to the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compare_value_against_range_bounds`: Reads a 16-bit word from a global table indexed by d0, then compares it against two signed bounds stored at offsets 402 and 406 of the structure in a5.
- `frag_move_st_movem_rts`: Short code fragment that copies d0 to the memory at an offset from a5, then sets the memory at an offset from a5 to all ones, then restores saved registers from the stack, then returns.
- `frag_move_st_movem_rts_2`: Short code fragment that copies d0 to the memory at an offset from a5, then sets the memory at an offset from a5 to all ones, then restores saved registers from the stack, then returns.
- `compare_and_update_slot_bounds`: Reads a word from offset 22 of an entry in a table indexed by d0, then compares it against two 32-bit bounds stored at offsets 402 and 406 of the structure in a5.
- `frag_move_st_movem_rts_3`: Short code fragment that copies d3 to the memory at an offset from a5, then sets the memory at an offset from a5 to all ones, then restores saved registers from the stack, then returns.
- `frag_move_st_movem_rts_4`: Short code fragment that copies d3 to the memory at an offset from a5, then sets the memory at an offset from a5 to all ones, then restores saved registers from the stack, then returns.
- `initialize_audio_dma_channels`: Loops four times over a source data table, copying channel parameters into a destination buffer at custom chip offset 160 while computing a checksum via XOR and rotate operations.
- `parse_route_data_set_view_params`: Reads a sequence of flag bytes from a table pointed to by a0, using each byte's sign to decide whether to advance through the table or skip ahead.
- `process_pending_audio_channel_requests`: Checks two flag bytes at offsets 400 and 401 of a5; if either is nonzero, it clears the flag and calls another routine with the corresponding word value from offset 402 or 406 along with channel indices 1 and 2.
- `register_audio_channel_entry`: Computes an entry address from a table base plus d0, reads a word at offset 20 of that entry and adds d2 to it.
- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `handle_audio_dma_interrupts`: Reads the custom interrupt request register and checks for audio DMA bits 8 and 9; for each active bit, calls a helper routine to copy audio data from a table into the corresponding audio channel at offset 176 or 192 in the custom chip registers, then enables that channel's DMA by writing to the interrupt enable and DMA control registers and clears the pending flag byte.
- `copy_audio_data_with_loop`: Tests a word at a0 for zero or negative sign to decide whether to exit early.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `init_audio_and_timer`: Clears 52 longs at a global buffer, then iterates over two entries building an audio playback table with volume values, sample pointers, and handler function pointers per channel.
- `reset_state_and_reload_pointer`: Saves all registers, zeroes 16-bit fields at offsets 168, 184, 200 and 216 of the structure in a6, sets the 16-bit field at offset 150 to 15 and the field at offset 154 to 8192, then copies a global pointer into a global variable after first reading that same variable's current value.
- `mute_audio_and_clear_dma`: Zeroes all four audio volume registers (AUD0VOL through AUD3VOL) by writing zero to offsets 168, 184, 200, and 216 of the custom chip base.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `process_fragment_movement_entries`: Reads a count from a data table at PC-relative offset, then iterates that many fragment movement entries by resolving base-plus-offset pointers.
- `parse_single_route_entry`: Computes a source pointer by adding a base address, an offset register, and a word-sized value at the head of the output structure in a2, then reads one byte from that pointer.
- `parse_route_entry_header`: Reads two bytes from the source pointer in a3 into d3 and d4, advances the output pointer in a2 by three words, then combines d1 with the first byte to form a 16-bit value masked with 496.
- `dispatch_route_entry`: Stores a route entry header into a buffer pointed to by a2, copies associated data from a table indexed by a value in d7 via a3, and dispatches further processing through a jump table at offset 38 of the structure in a5 based on a computed index from d3.
- `frag_adda_addq_subi_bmi_add_movea`: Short code fragment that adds 12 to a2, then adds 6 to a4, then subtracts 11 from d3, then branches if the last result was negative, then adds d3 to d3 (2 times in a row), then copies an indexed entry from a5 to a3.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a3, so the target is only known at run time.
- `finalize_and_restore_interrupts`: Copies two 16-bit values from offsets -12 and -18 of the structure in a2 into a buffer pointed to by a4, then shifts d0 right one bit at a time in a loop.
- `frag_move_bra`: Short code fragment that copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 63 to the memory at an offset from a5, then copies d4 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies d4 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_andi_or_bra`: Short code fragment that masks a fixed memory address with 253, then merges d4 into a fixed memory address, then jumps to another point in the code.
- `frag_adda_addq_cmp_slt_beq_move_bra`: Short code fragment that adds 12 to a2, then adds 8 to a4, then compares d7 with the memory at an offset from a2, then sets the memory at a2 if the comparison was less, then branches if the last result was zero, then copies d7 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies d6 to the memory at an offset from a2, then jumps to another point in the code.
- `dispatch_via_computed_table_index`: Reads a word from offset 8 of a table pointed to by a0, subtracts 8 from it, and if the result is not negative doubles it twice to form an index.
- `frag_adda_suba_dbra_rts`: Short code fragment that adds 32 to a0, then subtracts 16 from a4, then loops back while counting down d0, then returns.
- `frag_move_sub_cmpi_bpl_bra`: Short code fragment that copies the memory at an offset from a0 to d2, then subtracts d2 from the memory at an offset from a0, then compares the memory at an offset from a0 with 113, then branches if the last result was not negative, then copies 113 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_add_cmpi_bmi_bra`: Short code fragment that copies the memory at an offset from a0 to d2, then adds d2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 856, then branches if the last result was negative, then copies 856 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `dispatch_via_jump_table`: Reads a word from offset -2 of the structure in a5, subtracts the word at offset 16, negates the result, and uses it as an index into a byte-sized jump-offset table to branch.
- `store_table_word_and_jump`: Reads a word at offset 10 of a0, masks it with 15, doubles it, adds the word at offset 14, and clamps the result to a maximum of 72.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address, then copies 25 to a fixed memory address, then copies an address to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 8192 to a fixed memory address, then returns from the exception.
- `frag_tst_move_rte_2`: Short code fragment that tests a fixed memory address, then copies a location in the code to a fixed memory address (3 times in a row), then copies 8192 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `manage_timed_state_with_countdown`: Tests a byte at offset 274 of the structure in a5; if nonzero it clears that byte and several adjacent fields (offsets 266, 262, 275) to reset state.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_vbl_interrupt`: An interrupt handler that saves all registers, checks the CIAA interrupt request bit 4 in the custom chip's INTREQR register, and if set calls another routine then acknowledges with value 32.
- `handle_keyboard_interrupt`: An interrupt handler that saves all registers, checks CIAA interrupt control register bit 3, and if set reads a byte from the CIAA serial data register, inverts it, writes 87 to the CIAA control register A, clears the serial data register, then calls two subroutines with the inverted byte.
- `set_or_clear_bit_flag`: Reads a byte from d0, rotates it right by one to compute a byte index and a bit position within that byte.
- `frag_ror_bmi_lea_andi_move_rts`: Short code fragment that rotates d0 right by 1, then branches if the last result was negative, then loads the address of a location in the code into a0, then masks d0 with 127, then copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `frag_moveq_exg_move_btst_beq_dbra_bra`: Short code fragment that loads 31 into d2, then exchanges d0 and d1, then copies d1 to a fixed memory address, then copies 32 to a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `initialize_fields_and_disable_interrupts`: Stores the value 32767 into four 16-bit words at offsets 150, 156, 148, and 158 of the structure in a6.
- `advance_lcg_and_hash_result`: Advances a global 32-bit linear congruential generator by doubling it in a loop over the bits of d0, XOR-ing with constant an address whenever the carry or zero flag is set after each shift.
- `build_distance_lookup_table`: Builds a 128-by-128 lookup table at a global buffer by iterating two indices d1 and d2 from 0 to 127.
- `initialize_chipset_bitplanes_and_tables`: Calls three sub-routines for chipset setup, then fills three parallel 8-entry tables with packed color values starting from a base value incremented by 904 each step.
- `wait_vbg_3`: Short code fragment that copies 32 to the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then returns.
- `frag_cmpi_bcs_clr_rts`: Short code fragment that compares the memory at an offset from a5 with 2, then branches if the carry flag is set, then clears the memory at an offset from a5, then returns.
- `frag_bclr_btst_beq_rts`: Short code fragment that clears bit 0 of the memory at an offset from a5, then tests bit 0 of the memory at an offset from a5, then branches if the last result was zero, then returns.
- `compute_masked_joystick_state`: Copies byte 159 to byte 160 in the structure at a5, then checks bit 1 of offset 0 and jumps through a function pointer at offset 270 if set.
- `clear_seven_map_tables`: Clears seven two-dimensional 16-bit map tables by writing a sentinel value of -1 as the first word of each row and then zeroing all remaining words in that row, iterating over rows and columns with dimensions ranging from 16x12 up to 32x86 for each successive table at increasing memory addresses.
- `interpolate_color_channel_values`: For each of a count of entries in d1, reads two 16-bit words from the tables pointed to by a1 and a2, extracts three nibble fields (bits 8-11, bits 4-7, and bits 0-3), linearly interpolates between them over a span determined by d0 minus one, and ORs the resulting intermediate values into successive word-sized entries of the bitmap at a0 with a stride of twice the count in d7.
- `build_descriptor_table_entries`: Loops 15 times, writing a constant value and the address of a data block into a table at each iteration, then calls another routine with registers saved on the stack; after the loop it adjusts a pointer by subtracting an offset.
- `emit_blitter_command_words`: Initializes a global flag byte to zero, then repeatedly calls another routine to obtain values in d0, checking bit 8 of d0 after adding d2; when that bit is set and the flag is clear it writes the long constant a fixed address to the output buffer at a0 and sets the flag.
- `frag_move_andi_ror_ori_rts`: Short code fragment that copies d0 to d1, then masks d1 with 255, then rotates d1 right by 8, then merges an address into d1, then copies d1 to the memory at a0 (advancing a0), then copies 264 to the memory at a0 (advancing a0), then copies 120 to the memory at a0 (advancing a0), then copies 266 to the memory at a0 (advancing a0), then copies 120 to the memory at a0 (advancing a0), then returns.
- `frag_move_andi_ror_ori_rts_2`: Short code fragment that copies d0 to d1, then masks d1 with 255, then rotates d1 right by 8, then merges an address into d1, then copies d1 to the memory at a0 (advancing a0), then copies 264 to the memory at a0 (advancing a0), then copies 65506 to the memory at a0 (advancing a0), then copies 266 to the memory at a0 (advancing a0), then copies 65506 to the memory at a0 (advancing a0), then returns.
- `update_sprite_descriptor_pointers`: Swaps two global 32-bit pointer variables, then loops four times writing a computed address into eight-byte-strided entries starting at an absolute memory location, incrementing by 30 each iteration.
- `compute_integer_square_root`: Takes a 16-bit unsigned value in d0 and counts trailing zero bits by rotating left until the carry is set, then constructs a power-of-two divisor from that count.
- `reset_game_state_struct`: Clears numerous fields across a game state structure pointed to by a5, zeroing longwords, words, and bytes at offsets 70 through 566, while preserving bit 5 of the byte at offset 0.
- `frag_muls_add_andi_or_rts`: Short code fragment that multiplies d2 by the memory at an offset from a5 (signed), then adds d1 to d2, then masks an indexed entry from a1 with 8176, then merges d0 into an indexed entry from a1, then returns.
- `frag_muls_add_andi_or_rts_2`: Short code fragment that multiplies d2 by the memory at an offset from a5 (signed), then adds d1 to d2, then masks an indexed entry from a1 with 57359, then merges d0 into an indexed entry from a1, then returns.
- `frag_movem_lea_movea_add_muls_clr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a5 to a2, then adds an indexed entry from a2 to d1, then multiplies d1 by 8 (signed), then clears an indexed entry from a1, then restores saved registers from the stack, then returns.
- `set_flag_and_search_table`: Sets a byte to 255 in a global array at an index computed from d0, d1, and a value read through a pointer at offset 100 of a5 plus offset 10, multiplied by 8.
- `frag_lea_dbra_movem_rts`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `clear_flag_in_array`: Clears a single byte to zero in a global array at an index computed by adding a value read through a pointer at offset 100 of a5 plus offset 12 (indexed by d0) to d1, then multiplying the sum by 8.
- `set_flag_and_search_table_2`: Sets a byte to 255 in a global array at an index computed from d0, d1, and a value read through a pointer at offset 100 of a5 plus offset 12, multiplied by 8.
- `frag_lea_dbra_movem_rts_2`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `clear_flag_in_array_2`: Clears a single byte to zero in a global array at an index computed by adding a value read through a pointer at offset 100 of a5 plus offset 14 (indexed by d0) to d1, then multiplying the sum by 8.
- `set_flag_and_search_table_3`: Sets a byte to 255 in a global array at an index computed from d0, d1, and a value read through a pointer at offset 100 of a5 plus offset 14, multiplied by 8.
- `frag_lea_dbra_movem_rts_3`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_movea_add_muls_clr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a5 to a2, then adds an indexed entry from a2 to d1, then multiplies d1 by 14 (signed), then clears an indexed entry from a1, then restores saved registers from the stack, then returns.
- `set_flag_and_search_table_4`: Sets a byte to 255 in a global array at an index computed from d0, d1, and a value read through a pointer at offset 100 of a5 plus offset 16, multiplied by 14.
- `frag_lea_dbra_movem_rts_4`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_move_lea_movea_adda_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then adds an address to a0, then copies 1 to an indexed entry from a0, then copies the top of the stack to a0, then returns.
- `frag_move_lea_movea_adda_clr_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then adds an address to a0, then clears an indexed entry from a0, then copies the top of the stack to a0, then returns.
- `lookup_words_from_tables`: Reads three words from offsets 194, 196, and 198 of the structure in a5, uses each as an index into separate lookup tables via PC-relative addressing, and stores the results at offsets 200, 202, and 204.
- `copy_bytes_through_lookup`: Copies 20 bytes from a source buffer pointed to by a1 into a destination at offset 30 of the structure in a5, using each source byte as an unsigned index into a 64-byte table addressed PC-relative to look up and store the replacement byte.
- `find_indices_in_table`: For each of 20 bytes read from the buffer in a0, searches a 64-byte table for a matching entry and stores the found index (or zero if not found) into a destination array at offset 10 of the structure in a5.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (5 times in a row), then returns.
- `frag_move_rts_4`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5 (5 times in a row), then returns.
- `compose_status_display_buffer`: Clears 20 bytes at offset 10 of the structure in a5, then loops 8 times reading bytes from offset 88 to select character entries from a table and calling a formatting subroutine for each.
- `parse_config_and_apply_bitmask_2`: Reads configuration values via repeated string-reading calls, stores them at offsets 192, 96, 190, and 188 of the parameter block (shifting some left by 4), then applies a bitmask: iterates over offset bytes reading backwards from the end of the block, clearing or setting bits in a table based on each byte's bit 0.
- `parse_config_and_apply_bitmask`: Reads configuration values via repeated calls to a string-reading routine, storing them at offsets 192, 96, 190, 188 (shifted left by 4 and ORed with 15), 194, 196, 198, and 660 of the structure in a5, after first zeroing 32 bytes starting at offset 661.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `set_bits_by_mask_pattern`: Reads a count byte and a value byte from the buffer in a1, then loops that many times.
- `clear_bits_from_bitmask_table`: Reads a count and an offset byte from the parameter block in a1, then loops that many times: if bit 0 of d0 is set, it computes a byte index by shifting the offset right by 3 and clears the corresponding bit within the bitmask table pointed to by a0.
- `test_bits_and_build_result_mask`: Reads a count from the parameter block in a1, then iterates over offset bytes reading backwards from the end of that block.
- `validate_xor_keyed_words_in_loop`: Saves all registers, reads a counter and a stream pointer from inline data, then loops up to 5 times comparing each longword from the stream XORed with a fixed key against consecutive words in a buffer; branches away on mismatch or after completing all comparisons.
- `validate_chunk_header_and_set_flag`: After a loop decrements a counter in d7, compares five consecutive 32-bit words at the buffer pointed to by a0 against hardcoded magic constants; if all five match, stores byte value 1 at offset 9 of the structure in a5, restores registers from the stack frame, and returns -1.
- `deserialize_record_into_structure`: Reads two longwords from the stream in a2 into fields at offsets 88 and 92 of the structure in a5, copies 9 bytes into offset 650, clears 32 bytes starting at offset 661, then reads two more bytes into offsets 661 and 660.
- `convert_bcd_to_packed_hex`: Takes a 16-bit BCD value in d0, extracts four nibbles and converts them to a decimal number by multiplying each nibble by its place value (1000, 100, 10, 1).
- `convert_packed_hex_to_bcd`: Reverses the transformation in R4: rotates right by 2, XORs with the same constant, then extracts nibbles from d0 checking each against a maximum (9 for the first three, 5 for the last).
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `init_deep_route_rp`: Checks a global flag, sets custom viewport coordinates and dimensions, then calls a helper routine six times to configure specific map tiles using values from a data structure.
- `copy_interleaved_pixel_rows`: Loops 4 times, copying one byte at a time from the source buffer in a0 to the destination in a1.
- `advance_region_transition_phase`: Sets two blitter register pairs with different longword values, clears 32 word entries in two separate global tables, then increments a phase counter at offset 84 of the structure in a5 and sets bit 2 of the flags byte at offset 0 when the counter reaches 15.
- `manage_region_transition_phases`: Manages multi-phase region transitions by decrementing or incrementing a phase counter at offset 84 of the structure in a5, calling sub-routines to load region data, copy palette entries, update sprite descriptors, and rotate coordinate history buffers at each phase boundary.
- `rotate_coordinate_history_buffers`: Shifts three pairs of longword fields within the structure at a5 downward (offset 532 to 528, 524 to 520), storing the oldest value.
- `load_region_definition`: Looks up a region definition entry from a table indexed by the value at offset 96 of the structure in a5, then copies numerous fields (dimensions, pointers, flags) into offsets throughout the structure.
- `load_region_data_from_table`: Initializes sentinel values and flags in the structure at a5, then indexes into a data table using an index from a prior call to select a region entry containing tile pointers, coordinate offsets scaled by 16, sprite-table pointers scaled by 8 or 14, and several word parameters stored at offsets 460 through 474.
- `copy_palette_entries_and_clear_buffer`: Computes an offset from two word fields at offsets 80 and 82 of the structure in a5 multiplied by 32, indexes into a table at offset 104, then copies 16 words to one global table and another 16 words to a second global table.
- `copy_words_to_display_buffer`: Sums two word fields at offsets 80 and 82 of the structure in a5, shifts the sum left by 5 to form a byte offset, then indexes into a pointer stored at offset 104 of that structure.

### Dragonstone (1994)(Core)(M3)(Disk 2 of 4).adf:blocks 2-1685 (bytes 1024-863232)#unpacked (raw code file, load address unknown)

- `dispatch_event_via_jump_table`: Shifts the low word of d0 left by two and uses it as an index into a global jump table; if the result is non-negative it performs an indirect jump through that table.
- `initialize_scene_data_and_display`: Writes 32 to offset 156 of the structure in a6, then checks bit 5 of the byte at offset 31 and returns immediately if clear.
- `scatter_byte_rows_into_strided_buffer`: Reads a character code from the buffer in a0, subtracts 32, multiplies by 24 to index into a global table via a2, then loops 40 times copying one byte per iteration from consecutive source bytes into destination positions spaced 40 bytes apart starting at a1.
- `scatter_word_rows_into_strided_buffer`: Reads a character code from the buffer in a0, subtracts 32, multiplies by 96 to index into a global table via a2, then loops 48 times copying one word per iteration from consecutive source words into destination positions spaced 40 bytes apart starting at a1.
- `lookup_string_index_and_scatter_words`: Reads a character from the buffer in a0 and searches a global null-terminated string table via a3 to find its index by comparing bytes until a match.
- `frag_movem_addq_bsr_moveq_cmpi_bne_rts`: Short code fragment that saves registers on the stack, then adds 1 to the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then compares the memory at an offset from a5 with 15, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_movem_subq_bsr_moveq_tst_bne_rts`: Short code fragment that saves registers on the stack, then subtracts 1 from the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `copy_record_block_to_scratch_buffer`: Reads a 16-bit index from offset 26 of the structure in a5, multiplies by 46, and adds it to offset 476 of that structure to locate a source record.
- `increment_index_and_copy_records`: Increments the 16-bit counter at offset 22 of the structure in a5, calls another routine to copy paired records to scratch tables, then returns -1 unless the counter equals 15, in which case it returns 0.
- `decrement_index_and_copy_records`: Decrements the 16-bit counter at offset 22 of the structure in a5, calls another routine to copy paired records to scratch tables, then returns -1 unless the counter equals 0, in which case it returns 0.
- `copy_paired_records_to_scratch_tables`: Reads a 16-bit index from offset 22 of the structure in a5, multiplies by 14, and adds it to offsets 252 and 28 of that structure to locate two source arrays.
- `increment_second_index_and_copy`: Increments the 16-bit counter at offset 24 of the structure in a5, calls another routine to copy records and interpolate bitmaps, then returns -1 unless the counter equals 15, in which case it returns 0.
- `decrement_index_and_copy_bitmaps`: Decrements the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy records and interpolate bitmaps using that index.
- `copy_records_and_interpolate_bitmaps`: First copies 6 words from offset 252 plus index times 14 of the structure in a5 into a PC-relative table.
- `accumulate_offsets_and_fill_display`: Increments a global frame counter, computes a combined offset from two PC-relative tables indexed by masked values of that counter, writes three consecutive 32-bit entries spaced 14 bytes apart into a buffer area, accumulates ten longword deltas across another table, then calls two sub-routines eleven times with fixed destination addresses to populate display data.
- `decode_word_into_display_fields`: Reads a 16-bit word from a0, masks with 127, and advances a0 by 4.
- `unpack_bitfield_entry_data`: Reads a 16-bit word from the buffer in a0, masks it with 127, and stores the low nibble multiplied by 17 (bitwise NOT) as a byte at offset 3 of the structure in a2.

### Dragonstone (1994)(Core)(M3)(Disk 3 of 4).adf:blocks 2-1563 (bytes 1024-800768)#unpacked (raw code file, load address unknown)

- `dispatch_event_via_jump_table_2`: Shifts the low word of d0 left by two and uses it as an index into a global jump table; if non-negative it jumps indirectly through that entry.
- `initialize_scene_data_and_display_2`: Writes 32 to offset 156 of the structure in a6, then checks bit 5 of the byte at offset 31 and returns if clear.
- `scatter_byte_font_glyphs`: Reads 40 character codes from the buffer in a0, subtracts 32 from each to index into a byte font table with stride 24, and copies 24 bytes per glyph into a destination buffer in a1 using a stride of 40 bytes between columns.
- `scatter_word_font_glyphs`: Reads 20 character codes from the buffer in a0, subtracts 32 from each to index into a word font table with stride 96, and copies 48 words per glyph into a destination buffer in a1 using a stride of 40 bytes between columns.
- `scatter_named_word_glyphs`: Reads 20 character codes from the buffer in a0, searches a null-terminated name table to find each code's index, then copies 48 words per glyph from a word font table with stride 96 into a destination buffer in a1 using a stride of 40 bytes between columns.
- `increment_index_and_copy_word_array`: Increments the 16-bit counter at offset 26 of the structure in a5 by one, then calls another routine to copy a word array from the structure using that index.
- `decrement_index_and_copy_word_array`: Decrements the 16-bit counter at offset 26 of the structure in a5 by one, then calls another routine to copy a word array from the structure using that index.
- `copy_word_array_from_struct`: Reads a 16-bit index at offset 26 of the structure in a5, multiplies it by 44 to compute an offset into data starting at offset 486 of the same structure, and copies 21 consecutive words from that location into a global buffer.
- `increment_index_and_copy_dual_arrays`: Increments the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy dual word arrays from the structure using that index.
- `decrement_index_and_copy_dual_arrays`: Decrements the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy dual word arrays from the structure using that index.
- `copy_dual_word_arrays_from_struct`: Reads a 16-bit index at offset 22 of the structure in a5, multiplies it by 14 to compute an offset into two arrays starting at offsets 262 and 38 respectively, then loops 6 times copying one word from the first array to each of two global buffers and one word from the second array to a third global buffer.
- `increment_index_and_interpolate_grid`: Increments the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy a word array and interpolate a grid using that index.
- `decrement_index_and_interpolate_grid`: Decrements the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy a word array and interpolate a grid using that index.
- `copy_word_array_and_interpolate_grid`: The first part copies 6 words from an array at offset 262 plus index times 14 in the structure in a5 into a global buffer.
- `update_scroll_and_fill_color_slots`: Adds 32768 to a global scroll counter, computes an address from the lower 6 bits masked and multiplied by 36 plus a base offset, then writes that address as two 32-bit entries with stride 12 into a local buffer.

### Dragonstone (1994)(Core)(M3)(Disk 4 of 4).adf:blocks 2-991 (bytes 1024-507904)#unpacked (raw code file, load address unknown)

- `dispatch_via_function_table`: Takes a 16-bit index in the low word of d0, shifts it left by 2, and if non-negative uses it as an offset into a global jump table to dispatch to one of several handlers via an indirect jump.
- `load_scene_data_and_init`: Sets a word at offset 156 of the structure in a6 to 32, checks bit 5 of the byte at offset 31, and returns if clear.
- `scatter_byte_glyphs_alternate_table`: Reads 40 character codes from the buffer in a0, subtracts 32 from each to index into a byte font table with stride 24, and copies 24 bytes per glyph into a destination buffer in a1 using a stride of 40 bytes between columns; functionally identical to another routine but referencing a different font data table.
- `scatter_word_glyphs_alternate_table`: Reads 20 character codes from the buffer in a0, subtracts 32 from each to index into a word font table with stride 96, and copies 48 words per glyph into a destination buffer in a1 using a stride of 40 bytes between columns; functionally identical to another routine but referencing a different font data table.
- `copy_sprite_entries_from_table`: Reads 19 byte indices from the buffer in a0, matches each against a PC-relative lookup table to find an index, multiplies by 96 to offset into a global data table, then copies 48 words with stride 40 into the output buffer at a1, advancing a1 by 2 after each entry.
- `frag_movem_addq_bsr_moveq_cmpi_bne_rts_2`: Short code fragment that saves registers on the stack, then adds 1 to the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then compares the memory at an offset from a5 with 15, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_movem_subq_bsr_moveq_tst_bne_rts_2`: Short code fragment that saves registers on the stack, then subtracts 1 from the memory at an offset from a5, then calls another routine, then restores saved registers from the stack, then loads 255 into d0, then tests the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `copy_word_records_to_scratch`: Reads a 16-bit index from offset 26 of the structure in a5, multiplies it by 56, adds it to offset 486 of that structure to locate source data, then copies 27 words with stride 4 into a PC-relative global table.
- `increment_index_and_copy_paired_records`: Increments the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy paired records to scratch tables using that index.
- `decrement_index_and_copy_paired_records`: Decrements the 16-bit counter at offset 22 of the structure in a5 by one, then calls another routine to copy paired records to scratch tables using that index.
- `copy_paired_records_to_scratch_tables_2`: Reads a 16-bit index from offset 22 of the structure in a5, multiplies by 14, and adds it to offsets 262 and 38 of that structure to locate two source arrays; then copies 6 words from each source into three separate PC-relative global tables with stride 4.
- `increment_index_and_copy_bitmaps`: Saves all registers, increments the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy records and interpolate bitmaps.
- `decrement_index_and_copy_bitmaps_2`: Saves all registers, decrements the 16-bit counter at offset 24 of the structure in a5 by one, then calls another routine to copy records and interpolate bitmaps.
- `copy_records_and_interpolate_bitmaps_2`: First copies 6 words from offset 252 plus index times 14 of the structure in a5 into a PC-relative table.
- `update_sprite_pointers_and_copy_tiles`: Adjusts two counters at offsets 30 and 34 of the structure in a5 by subtracting constants, masks each to 7 bits, multiplies by 36, adds a base address, and stores the resulting addresses into two pairs of PC-relative entries.
