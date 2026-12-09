# Game 6014 (qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06014). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910048 top-level bytes in 37 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 74 raw-word lines |
| Functions named and described | pass, 177 of 177 named (0 author symbols), 177 of 177 described (85 by rule, 69 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 979 of 979 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 65408 bytes, 44 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4090 of 4090 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 301988 |
| code | 10054 |
| data | 101592 |
| padding | 6942 |
| unused | 489472 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:Type | 2 | 117 | 2 |
| Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qattro | 1 | 89 | 3 |
| 8 | 1 | 62 | 2 |
| diskfont.library | 13 | 830 | 67 |
| Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:bootblock | 1 | 64 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 434 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 40 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 523 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 552 | 6 |
| Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qattro#unpacked | 1 | 1379 | 44 |

## Cases handled

- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt1: ByteKiller Data (xfd)-packed, unpacked with ancient (1088 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt2: ByteKiller Data (xfd)-packed, unpacked with ancient (1060 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt3: ByteKiller Data (xfd)-packed, unpacked with ancient (1156 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt4: ByteKiller Data (xfd)-packed, unpacked with ancient (1052 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt5: ByteKiller Data (xfd)-packed, unpacked with ancient (1140 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt6: ByteKiller Data (xfd)-packed, unpacked with ancient (1032 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt7: ByteKiller Data (xfd)-packed, unpacked with ancient (1028 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt8: ByteKiller Data (xfd)-packed, unpacked with ancient (1104 -> 32000 bytes)
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qatt9: ByteKiller Data (xfd)-packed, unpacked with ancient (1056 -> 32000 bytes)
- runtime segment an address (play-rs-m1500): 24 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 34 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 389 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 443 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qattro: crunched executable unpacked with ancient scan (TetraPack 2.1 (xfd), 29756 -> 65408 bytes), 24 of 24 windows confirmed in reference RAM, loaded at an address: recovered as u9
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 branch displacement, 1 immediate+displacement, 1 immediate
- qattro (1989)(silverbyte creative)[cr nrg][t +10 nrg]/Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf: blocks 1721-1759 (bytes 881152-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.45)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `frag_move_nop_dbra_rts` (runtime segment an address (play-rs-m1500)): Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 231 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns. Kind: disk hardware check. Pass path: CIAB_PRB writes followed by delay loop, then return.

## Functions


### Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qattro

- `process_bit_data_2`: Processes 32-bit data by rotating bits right, handling conditional operations based on bit values, and storing results through pointer arithmetic.
- `rotate_and_store`: Rotates a 32-bit value right by one bit and stores the result in a global variable, then returns the rotated value.
- `process_bit_data`: Processes bit data through recursive calls and bit manipulation operations, handling conditional branches based on comparison results and performing shifts and rotations on data values.

### 8

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `update_font_data`: Calls a routine to get a structure pointer, stores a value from a register at offset 34 of that structure if the pointer is not zero, then calls another routine.

### diskfont.library

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `initialize_font_structure`: Initializes a font structure by setting up library handles, calling library routines to open resources, and configuring linked list pointers for memory management.
- `free_font_memory_2`: Frees memory allocated for font structures by removing nodes from linked lists, calling library routines to unload segments, and updating reference counts in the font management system.
- `manage_font_resources`: Manages font resources by checking conditions related to font structure fields, calling library routines twice if conditions are met, storing a value from the structure at a specific offset, and handling cleanup operations for font segments.
- `free_font_memory`: Checks conditions related to font structure fields, calls library routines twice if conditions are met, stores a value from the structure at offset 34, and updates linked list pointers before returning the stored value.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `frag_subq_beq_btst_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `process_font_characters`: Processes font character data from a disk file, updates pointer locations, and handles character copying logic while adjusting counters.
- `update_character_position`: Updates the position and pointer of character data while adjusting counters and handles character copying logic.
- `copy_character_data`: Copies character data from a source buffer to a destination location while updating counters and pointers, then increments a global counter and updates related structure fields.
- `process_font_data_2`: Reads font file data from a disk, extracts character information, and updates font pointer locations while tracking memory usage.
- `update_font_pointer`: Adjusts a font pointer by subtracting a word value from it and updates related counters.
- `copy_font_character`: Copies character data from a source buffer to a destination location while updating counters and pointers, and processes font information through a series of conditional checks and data transfers.
- `process_font_data`: Processes font data by copying character information from a source structure to a destination buffer, updating counters and pointers during iteration.
- `calculate_negative_size`: Calls three library routines with parameters from the structure, then returns zero if the input value is non-negative or the negated input if it's negative.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `calculate_adjustment`: Calculates a adjusted value based on word differences and bitwise comparisons between two structures, then applies adjustments from a table using bit operations.
- `adjust_offset_sum`: Adjusts a running total by subtracting values from a table based on bitwise comparisons of byte pairs from two memory locations, iterating seven times to process individual bits.
- `calculate_offset_sum`: Reads values from a table at calculated offsets, accumulates them into a running total, and returns the final sum after processing seven iterations.
- `load_table_entry`: Reads a value from a table at a calculated offset, adds it to a running total, and continues until a counter reaches seven, then returns the accumulated sum.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `load_font_data`: Copies font name data, opens a font file, processes font structure fields, and updates global variables based on font metrics comparisons.
- `process_font_data_3`: Processes font data by calculating adjustments, clearing memory locations, and updating structure fields based on comparisons between values.
- `frag_clr_moveq_movea_bra`: Short code fragment that clears the memory at an offset from a6, then loads 255 into d3, then clears d7, then copies d7 to a2, then jumps to another point in the code.
- `update_font_entry`: Processes font table entries by calculating offsets, updating counters, and modifying structure fields based on comparisons and adjustments.
- `frag_move_jsr_ext_mulu_movea_adda_clr_a`: Short code fragment that copies a0 to the stack, then calls another routine, then copies d3 to d2, then sign-extends d2, then multiplies d2 by 260 (unsigned), then copies d2 to a0, then adds d5 to a0, then clears the memory at an offset from a0, then adds 4 to a7, then jumps to another point in the code.
- `clear_and_process`: Clears a word at a calculated offset in a table and processes entries based on comparisons, updating a global variable with the result of the comparison.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_move_movea_tst_beq_addq_bra`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d2, then tests the memory at a0, then branches if the last result was zero, then adds 1 to a0, then jumps to another point in the code.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d2 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d2, then returns.
- `frag_movea_moveq_tst_beq_addq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_cmp_bne_tst_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_subq_movea_cmp_ble_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then subtracts 1 from a1, then copies a1 to a0, then compares d0 with the memory at a0, then branches if the comparison was less or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_beq_cmp_bne_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to a0, then jumps to another point in the code.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `find_character_backward`: Calls another routine to get a string length, then searches backward through the string for a specific character and returns the pointer to that character or null.
- `frag_subq_bra`: Short code fragment that subtracts 1 from a0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `find_last_separator`: Searches for the last occurrence of either '/' or ':' characters in a string, returning the pointer to the found character or the original string if neither is found.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `initialize_custom_chipset`: Initializes custom chipset registers by writing a repeated pattern to chip memory, copies data blocks between memory locations, waits for vertical blank condition, and writes values to custom registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_sync`: Initializes a large memory area to zero, configures DMA settings, and synchronizes with vertical blank interrupts while managing system permissions and hardware states.
- `handle_input_and_dma`: Reads joystick input status, manages DMA configuration, and coordinates system cleanup including library closing and permission release.
- `setup_dma_and_pen`: Configures DMA channels and sets the graphics pen color using a library handle, then releases system permissions.
- `setup_audio_channels`: Writes fixed values to audio channel registers for two audio channels, enables DMA channels by setting a bit in the DMA control register, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 3 to a fixed memory address, then returns.
- `frag_cmpi_beq_move_rts_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies an address to a fixed memory address, then copies 8192 to a fixed memory address, then copies 200 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32770 to a fixed memory address, then returns.
- `frag_cmpi_beq_move_rts_3`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies an address to a fixed memory address, then copies 35584 to a fixed memory address, then copies 200 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `frag_cmpi_beq_move_rts_4`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies an address to a fixed memory address, then copies 2560 to a fixed memory address, then copies 300 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `frag_cmpi_beq_move_rts_5`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_beq_move_rts_6`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 2 to a fixed memory address, then returns.
- `frag_move_jsr_lea_rts_5`: Short code fragment that copies 53 to d0, then copies 245 to d1, then calls another routine, then copies 1 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_6`: Short code fragment that copies 290 to d0, then copies 245 to d1, then calls another routine, then copies 1 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_7`: Short code fragment that copies 166 to d0, then copies 224 to d1, then calls another routine, then copies 2 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_8`: Short code fragment that copies 166 to d0, then copies 224 to d1, then calls another routine, then copies 2 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_9`: Short code fragment that copies 78 to d0, then copies 245 to d1, then calls another routine, then copies 27 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_10`: Short code fragment that copies 78 to d0, then copies 245 to d1, then calls another routine, then copies 27 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_11`: Short code fragment that copies 78 to d0, then copies 245 to d1, then calls another routine, then copies 27 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_12`: Short code fragment that copies 78 to d0, then copies 245 to d1, then calls another routine, then copies 27 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_13`: Short code fragment that copies 78 to d0, then copies 245 to d1, then calls another routine, then copies 27 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts`: Short code fragment that copies 35 to d0, then copies 252 to d1, then calls another routine, then copies 13 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_2`: Short code fragment that copies 35 to d0, then copies 252 to d1, then calls another routine, then copies 13 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_14`: Short code fragment that copies 78 to d0, then copies 245 to d1, then calls another routine, then copies 27 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_15`: Short code fragment that copies 78 to d0, then copies 245 to d1, then calls another routine, then copies 27 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `call_move`: Wrapper that calls the graphics library function Move and returns its result to the caller.
- `call_text`: Wrapper that calls the graphics library function Text and returns its result to the caller.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 231 to a fixed memory address, then copies 45056 to d0, then loops back while counting down d0, then returns.
- `open_and_set_font`: Opens a library using a string pointer, stores the result in a global variable, calls a routine to get a font pointer, and sets that font using another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_multiple_tables`: Copies null-terminated data blocks from various source locations to fixed destination addresses, processing each block until a zero terminator is encountered.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address (7 times in a row), then returns.
- `frag_move_cmpi_bne_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies an address to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_coprocessor`: Initializes coprocessor registers and memory tables, sets up DMA control, and configures interrupt handling.
- `initialize_and_clear_2`: Initializes a global variable to 15 and clears a memory block starting at address an address, then performs a loop with a delay counter before calling another routine.
- `initialize_and_clear`: Initializes a global variable to 15 and clears a memory block starting at address an address, then performs a loop with a delay counter before calling another routine.
- `update_joystick_status`: Updates a global variable with incremented values and checks joystick input status, writing a byte value to a memory location while performing delay loops.
- `frag_beq_subi_bra_move_cmpi_rts`: Short code fragment that branches if the last result was zero, then subtracts 272 from d0, then jumps to another point in the code, then copies 96 to a fixed memory address, then subtracts 1 from d0, then compares d0 with 8, then branches if the last result was zero, then copies d0 to the memory at a3, then jumps to another point in the code, then returns.
- `decrement_cooldown_counter`: Decrements a short counter and returns early if it is non-zero.
- `decode_tile_stream`: Decodes a tile stream by reading commands from a buffer and processing different command types, including setting up parameters for tile decoding and handling special marker values.
- `frag_bsr_clr_move_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies an address to the memory at an offset from a6, then copies 0 to the memory at an offset from a6 (2 times in a row), then copies 59888 to the memory at an offset from a6, then copies 470 to the memory at an offset from a6, then calls another routine, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `decode_tile_block`: Decodes a compact tile stream from input pointer a1 into output buffer pointed to by a0 using a stride value in d6, handling repeat markers and copying tile data from a fixed table.
- `copy_word_array`: Copies a block of words from one memory location to another, using a calculated address offset and a fixed count of eight word elements.
- `frag_lea_lsl_adda_moveq_move_addq_dbra`: Short code fragment that loads the address of a location in the code into a1, then shifts d1 left by 6, then adds d1 to a1, then loads 7 into d3, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 8 to a1, then loops back while counting down d3, then returns.
- `clamp_joystick_axis`: Reads mouse movement data from a hardware register, processes it through another routine, shifts the result right by one bit, adds it to a global variable, then clamps that variable to the range 0-48.
- `skip_short_distance`: Computes the absolute difference between two signed bytes, returns immediately if the difference is less than 129, otherwise performs no operations.
- `update_input_state`: Updates a global variable based on joystick input and performs BCD adjustments, then processes tile data using a decoding routine.
- `render_hex_digit`: Extracts the high and low nibbles of a byte in D5 and stores the corresponding ASCII characters for the two hex digits into two memory locations.
- `frag_move_andi_cmpi_bne_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 63488, then compares d0 with 63488, then branches if the last result was not zero, then returns.
- `fill_level_data_table`: Fills a table with bytes and a flag, storing a pointer derived from an address into a jump table.
- `frag_move_lea_add_addq_dbra_rts`: Short code fragment that copies 131 to d0, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies the memory at a2 (advancing a2) to d1, then adds d1 to the memory at a1, then adds 8 to a1, then loops back while counting down d0, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `validate_index_and_reset_dma`: If the index in d0 exceeds the bound stored at offset 150 of a data table, it jumps out; otherwise it stores the index, copies a byte from an offset-152 table entry to offset 151, then loops four times setting up entries in a structure at offset 271 with pointers derived from a table at offset 783 and code offsets.
- `clear_dma_channels`: Sets a global variable to 255 and writes bit 15 to the DMACON register to enable DMA channels.
- `copy_player_state`: The routine copies a few bytes from a source structure to a destination structure.
- `reset_sprite_sprite_table`: The routine clears a flag byte, sets a small field to one, copies two bytes from a source structure into destination fields, then copies thirty-two bytes from a source pointer derived from an external table to a destination buffer.

### Qattro (1989)(Silverbyte Creative)[cr NRG][t +10 NRG].adf:qattro#unpacked

- `initialize_dma_and_coprocessor`: Initializes DMA channels and coprocessor registers with specific values, clears a memory block starting at address 65536, and sets up multiple tables with predefined data patterns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_counter_and_input`: Updates a counter value in global memory based on input conditions and performs conditional operations including delay loops and hardware register checks, while updating joystick/mouse status registers.
- `decrement_cooldown_counter_2`: Decrements a short counter and returns early if it is non-zero.
- `decode_tile_stream_2`: Processes tile stream data by reading from a pointer, handling different command codes, and performing memory operations based on the decoded values.
- `frag_bsr_clr_move_rts_2`: Calls another routine, clears memory at an offset from a6, copies specific values to memory locations at offsets from a6, then calls another routine and returns.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `decode_tile_block_2`: Decodes a compact tile block stream in a1 into a tile buffer pointed to by a0 using a stride in d6.
- `load_joystick_data`: Reads joystick axis movement from a hardware register, processes the value through another routine, shifts the result right by three bits, masks the result to 4 bits, then loads the processed value into a table at an offset calculated from the masked value.
- `frag_lea_lsl_adda_moveq_move_addq_dbra_2`: Short code fragment that loads the address of a location in the code into a1, then shifts d1 left by 6, then adds d1 to a1, then loads 7 into d3, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 8 to a1, then loops back while counting down d3, then returns.
- `clamp_joystick_axis_2`: Reads mouse movement data from a hardware register, calls another routine to process the value, shifts the result right by one bit, adds it to a global variable, and clamps the result between zero and forty-eight.
- `skip_short_distance_2`: Computes the absolute difference of two signed bytes in D0 and D1 as a word, and returns without further effect if the difference is less than 129.
- `update_game_state`: Updates a global variable based on input from hardware registers and calls another routine, then processes a loop that modifies memory locations according to the variable's value.
- `render_hex_digit_2`: Extracts the high and low nibbles of a byte in D5 and stores the corresponding ASCII characters for the two hex digits into two memory locations.
- `frag_move_andi_cmpi_bne_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 63488, then compares d0 with 63488, then branches if the last result was not zero, then returns.
- `fill_data_table`: Writes bytes and a flag into a table, then stores a pointer derived from an address into another table.
- `frag_move_lea_add_addq_dbra_rts_2`: Short code fragment that copies 131 to d0, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies the memory at a2 (advancing a2) to d1, then adds d1 to the memory at a1, then adds 8 to a1, then loops back while counting down d0, then returns.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `initialize_dma_channels`: Sets a global variable to 255 and writes the value 15 to the DMACON register to enable DMA channels.
- `copy_player_state_2`: The routine copies a few bytes from a source structure to a destination structure.
- `reset_sprite_sprite_table_2`: The routine clears a flag byte, sets a small field to one, copies two bytes from a source structure into destination fields, then copies thirty-two bytes from a source pointer derived from an external table to a destination buffer.
- `clear_memory_and_init`: Clears 32768 words of memory starting at address a fixed address, then initializes several global variables and hardware registers including a custom register at offset 14.
- `frag_move_cmpi_bne_bra`: Short code fragment that copies 1796 to a fixed memory address, then copies 3849 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 3849 to a fixed memory address, then copies 1796 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then copies 1796 to a fixed memory address, then copies 3849 to a fixed memory address, then copies 1796 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmpi_bne_bsr_bra`: Short code fragment that copies 1796 to a fixed memory address (2 times in a row), then copies 3849 to a fixed memory address, then copies 1 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `wait_for_vblank_and_init`: Waits for a specific vertical blank position using a hardware register, then initializes global variables and clears a memory block before proceeding.
- `initialize_game_state`: Initializes global variables and clears a large memory block at address a fixed address, then performs several hardware register operations including setting a bit in a control register and reading from a video position register.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `read_joystick_and_check_disk`: Reads joystick input state from hardware registers, performs several input checks, sets a global variable to one, tests a bit in a hardware register, and branches conditionally based on that test.
- `read_joystick_input`: Reads joystick input state from hardware registers and checks for specific button combinations, clearing global variables and performing memory operations based on the input conditions.
- `frag_cmpi_bne_bsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `close_and_permit`: Closes multiple libraries and releases system permits, then performs memory management operations including clearing a global variable and calling a system routine to free memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jsr_lea_rts_3`: Short code fragment that copies 35 to d0, then copies 252 to d1, then calls another routine, then copies 13 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_jsr_lea_rts_4`: Short code fragment that copies 35 to d0, then copies 252 to d1, then calls another routine, then copies 13 to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_dbra_rts`: Short code fragment that loops back while counting down d0, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_graphics`: Initializes bitmap and raster port structures with specific parameters, sets up global variables pointing to these structures, and clears the screen using a graphics library function.
- `calculate_audio_parameters`: Updates a function pointer at a fixed address, then enters a loop to calculate and store thirty values into a table by reading from a source area and performing arithmetic based on values found there, before clearing several memory locations and audio volume registers.
- `frag_move_clr_rts`: Short code fragment that copies a location in the code to a fixed memory address, then clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
