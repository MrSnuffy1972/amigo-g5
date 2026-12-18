# Game 6407 (Dragons Breath (1990)(Palace)[cr Galahad]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06407). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802672 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 135 of 135 named (0 author symbols), 135 of 135 described (76 by rule, 48 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 177 of 177 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2007 of 2007 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2057 |
| code | 6660 |
| data | 1788736 |
| padding | 4195 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 458 | 12 |
| dB | 1 | 231 | 14 |
| joy_acc-handler | 3 | 276 | 23 |
| 9 | 1 | 2 | 1 |
| 9 | 1 | 2 | 1 |
| diskfont.library | 13 | 830 | 67 |
| Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf:bootblock | 1 | 124 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 84 | 8 |

## Cases handled

- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf:ddata: high-entropy data file (7.99 bits/byte), classified as packed data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 14 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target
- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf: blocks 2-362 (bytes 1024-185856) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.63)
- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf: blocks 364-368 (bytes 186368-188928) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.48)
- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf: blocks 371-373 (bytes 189952-191488) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.94)
- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf: blocks 627-879 (bytes 321024-450560) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.19)
- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf: blocks 881-881 (bytes 451072-451584) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.07)
- Dragons Breath (1990)(Palace)[cr Galahad]/Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf: blocks 920-1757 (bytes 471040-900096) outside the filesystem hold data, not code (opcode density 0.005, entropy 7.05)
- 1 packed track region(s), 900096 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_object_structures`: Calls an allocation routine multiple times to build several object structures, populating fields at offsets 0 through 68 with values from tables indexed by computed tile IDs and other data.
- `allocate_object_and_load_tile_row`: Computes a tile index by shifting the object's ID left by 2 bits, reads a single byte from a table indexed by that value into offset 20 of the structure in a1, and stores the incremented index at offset 24.
- `copy_tile_row_to_map_buffer`: Computes a row offset by adding 11 to the value at offset 12 of the structure in a1 and stores it at offset 16, then sets a loop counter from offset 20 minus one into offset 80.
- `initialize_map_cell_and_find_adjacent`: Initializes a map cell at coordinates derived from offsets 16 and 20 of the structure in a1 by setting its type to 10, copying properties from a source cell, and incrementing a neighbor count if valid.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `allocate_object_slot_and_initialize`: Calls a resource allocation routine with parameters loaded from offsets 48, 52, and 64 of the structure in a1 along with a constant 320 and an index of 92, then stores the returned handle at offset 28.
- `initialize_object_and_release_resources`: Stores a value from offset 28 of the structure in a1 into a shared table at an index computed from offsets 36 and 40, then calls two resource-loading routines for offsets 92 and -134.
- `reset_object_and_clear_resources`: Clears fields at offsets 128 and 132 of the structure in a1, loads four values from offsets 92 through 104 into d1–d4, then makes several calls through a5 with command code 92 and different argument pointers.

### dB

- `relocate_jump_tables_and_start_main`: Saves the interrupt-enable mask from INTENAR, disables interrupts by writing 32767 to INTENAR, then walks a table of word offsets starting at offset 32 in chip RAM, relocating each entry by adding the base address.
- `relocate_jump_tables_and_enable`: Saves the current interrupt-enable mask from INTENAR, writes 32767 to INTENAR to disable interrupts, then walks a table of word offsets starting at a PC-relative address and converts each relative offset into an absolute pointer by adding the table base.
- `frag_jsr_move_bsr_rts`: Short code fragment that calls another routine, then copies a0 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then copies a fixed memory address to the memory at an offset from a4, then calls another routine, then returns.
- `load_and_decrypt_data_file`: Fills 16 global pointers with a fallback address, opens a file via a helper, reads its header to determine a record count by subtracting the ASCII zero from the first byte, then reads records in a loop.
- `frag_move_lea_bra`: Short code fragment that copies 32767 to a fixed memory address, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1 (advancing a1), then copies a0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `frag_jmp_move_movea`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a7 to d1, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `frag_jmp_movem_movea`: Short code fragment that jumps to another point in the code, then copies several registers to or from memory, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `frag_jmp_movem_movea_2`: Short code fragment that jumps to another point in the code, then copies several registers to or from memory, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `frag_jmp_movem_movea_3`: Short code fragment that jumps to another point in the code, then copies several registers to or from memory, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `frag_jmp_movea`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `frag_jmp_movem_movea_4`: Short code fragment that jumps to another point in the code, then copies several registers to or from memory, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `frag_jmp_movea_move`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `frag_jmp_movea_move_2`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a4 to a6, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.

### joy_acc-handler

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movem_bsr_addq_rts_jsr`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns, then does the same 4 steps again.
- `process_joystick_input_and_accumulate`: Reads joystick direction bits from a device register at offset 12, applies cross-direction correction via mask 514, then accumulates or subtracts signed division results into two global word variables for horizontal and vertical movement.
- `process_joystick_fire_button_state`: Reads CIAA_PRA and extracts bit 7 (fire button) into a field at offset -4 of the device structure in a5.
- `frag_move_or_beq_moveq_bra`: Short code fragment that copies 255 to d0, then copies d0 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then merges 32768 into d0, then branches if the last result was zero, then loads 0 into d0, then jumps to another point in the code.
- `initialize_joyacc_device_structures`: Stores several values including 16384 and fields from a pointer at offset 12 of a5 into a global data block and a nested structure.
- `process_indirect_pointer_list`: Calls a helper routine, stores a value from offset 16 of a pointer at offset 12 of a5 into a global variable, then repeatedly calls another routine with the value at offset 4 of that pointer until it returns zero.
- `frag_movea_movem_move_jmp`: Short code fragment that copies the top of the stack to a0, then saves registers on the stack, then copies a0 to the stack, then jumps to another point in the code.
- `frag_movea_movem_jmp`: Short code fragment that copies the top of the stack to a0, then restores saved registers from the stack, then jumps to the address in a0.
- `allocate_and_initialize_exec_resources`: Calls a helper, then zeroes 15 longwords starting at a global address using a loop controlled by a counter.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts_2`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `compute_absolute_value_with_sign_flag`: Saves d1 and d4, then tests the sign of the 32-bit value in d0; if negative it negates d0 and increments d4 as a sign indicator.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32bit_by_16bit_unsigned`: Saves d2 and d3, then checks whether the upper word of d1 is nonzero.
- `swap_and_rotate_words`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `call_library_vector_120`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `frag_jmp_movea_2`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a4 to a6, then jumps to another point in the code.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.

### 9

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### 9

- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.

### diskfont.library

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `open_library_and_init_node`: Stores the incoming library pointer and old base in globals, then opens dos.library and graphics.library via OpenLibrary using string references at offsets 280 and 292 from the program counter.
- `close_library_and_free_memory`: Library close routine that first calls CloseLibrary via the Exec base to release a resource pointed to by a global pointer, then computes a size from two 16-bit fields at offsets 16 and 18 of the structure in a6, adjusts a pointer backward by the value at offset 16, and calls FreeMem via Exec to release that memory block.
- `unload_segments_and_free_resources`: Library cleanup routine that walks a linked list starting from the node at offset 42 of the structure in a6.
- `close_diskfont_and_unlink_node`: Library close routine that checks two fields at offsets 38 and 40 of the structure in a6; if both indicate the library can be closed, it calls exec.CloseLibrary twice on two global handles, then calls exec.FreeMem to release a memory block whose size is computed from fields at offsets 16 and 18.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bclr_addq_move_rts`: Short code fragment that clears bit 7 of the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then copies a6 to d0, then returns.
- `frag_subq_beq_btst_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `populate_disk_font_entries`: Populates an output buffer with font character entries by iterating over linked lists of disk font directory records.
- `build_glyph_entries_from_font`: Iterates over a linked list of font character entries, measuring each string length, copying its bytes into a library-internal buffer tracked by a pointer at offset -4 of a6, and writing glyph entry records (type flag, buffer offset, width, height) into an output table while decrementing a remaining-space counter by the entry size plus 10 bytes per character.
- `copy_bytes_build_glyph_entries`: Copies bytes one at a time from a source buffer pointed to by a1 into a library-internal buffer (base from offset -4 of a6) at successive offsets tracked in d3, until the count in d4 is reached.
- `read_disk_font_directory_entries_2`: Checks bit 1 of d1, then allocates a 262-byte buffer and opens a disk font directory using a filename string from a data table.
- `scan_directory_for_font_entries`: Scans a disk directory by reading 4-byte entries and checking for type 6144 (font), then reads 260-byte font data records, copying each font name into a stack buffer and populating an output table at the pointer in a2 with a type flag of 2, a name offset, and size fields, incrementing a count at the pointer in a4 for each valid entry found.
- `copy_font_name_and_read_directory`: Copies bytes one at a time from a source pointer into a buffer at offset negative four of the frame pointer, incrementing a counter each iteration until it reaches a limit in a word register.
- `read_disk_font_directory_entries`: Loops reading 260-byte blocks from a file via a stub, and for each block that returns a full read, copies a 10-byte directory entry (type word set to 2, a long, a word, and two bytes) from the local stack buffer into the output table pointed to by a2, advancing the pointer by 10 bytes and incrementing a count.
- `allocate_and_return_error_code`: Calls two helper routines with a value from offset -8 of the frame pointer and another register, then allocates 164 bytes via a third helper.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `compute_scaled_offset_difference`: Computes a positional offset by taking the difference between a 16-bit value at offset 256 of the second structure and a 16-bit value at offset 4 of the first, scaling it by either 64 or -256 depending on the sign.
- `accumulate_scaled_table_offsets_2`: Subtracts a byte from offset 6 of the structure in a0 multiplied by 256 from an accumulator in d5, then XORs bytes at offsets 6 and 7 of that structure with bytes at offsets 258 and 259 of the structure in a1 to produce two mask values.
- `accumulate_scaled_table_offsets`: Subtracts a longword from a table indexed by the value in d6 (doubled for word offset) from an accumulator in d5, then loops up to seven times checking bit masks in d3 and d4 against a style byte at offset 259 of the structure pointed to by a1, subtracting from d5 via a second table when both mask conditions are met.
- `compute_scaled_offset_with_bound`: Multiplies d6 by 2, subtracts the corresponding word from a table at base address 72 into d5, doubles d3, increments d6, then compares d6 against 7; if d6 is less than or equal to 7 it returns d5 as the result, otherwise it branches away.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `load_disk_font_from_file`: Opens a font file by name, reads a header containing glyph dimensions, allocates memory for 264-byte glyph entries based on the character count from the header, and reads all glyph data into the allocated buffer.
- `load_and_process_disk_font_data`: Opens a file, reads a 4-byte header containing font dimensions, allocates memory for glyph entries of 260 bytes each, reads all glyph data, then iterates over the glyphs to find the tallest one and process each entry's bitmap resources.
- `frag_clr_moveq_movea_bra`: Short code fragment that clears the memory at an offset from a6, then loads 255 into d3, then clears d7, then copies d7 to a2, then jumps to another point in the code.
- `process_font_entries_and_register`: Iterates over 260-byte font entries indexed by a counter, calling a comparison routine on each entry's address (base in d5 plus index times 260) and tracking the maximum result in a local field.
- `frag_move_jsr_ext_mulu_movea_adda_clr_a`: Short code fragment that copies a0 to the stack, then calls another routine, then copies d3 to d2, then sign-extends d2, then multiplies d2 by 260 (unsigned), then copies d2 to a0, then adds d5 to a0, then clears the memory at an offset from a0, then adds 4 to a7, then jumps to another point in the code.
- `clear_font_entry_and_release_resources`: Clears a 16-bit field at offset 256 of a 260-byte entry indexed by d3 from a table in d5, then if d3 is negative releases several resources via helper routines (including freeing memory and closing handles), checks whether a returned pointer differs from the previous one stored at offset -4 of the frame, calls another helper to process it if so, and returns the value at offset -4.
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
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_beq_cmp_bne_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to a0, then jumps to another point in the code.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `search_buffer_for_byte_backwards`: Library routine that saves d2 and d3, loads a buffer pointer from offset 12 of the stack into d3 and a search byte from offset 19 into d2.
- `frag_subq_bra`: Short code fragment that subtracts 1 from a0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `check_string_for_delimiters`: Pushes registers d2 and d3, then calls a helper routine twice on the input pointer in d2, first searching for byte value 47 (slash) and if that returns zero searching for byte value 58 (colon).
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Dragons Breath (1990)(Palace)[cr Galahad](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `clear_screen_and_launch_payload`: Disables interrupts, clears the color registers for thirty rows, enables blitter and bitplane interrupts, and allocates a memory buffer.
- `install_bootblock_trap_handler`: Saves all registers, reads the current exception vector at offset negative 406 from the Amiga executive base pointer in a3 and stores it into a local buffer reached by a PC-relative lea, then writes its own address into that same vector to install itself as the handler.
- `patch_bootblock_with_code`: Checks for a magic constant at offset 124 from a1 and replaces it with a branch opcode if found, then checks for another magic constant at a negative offset from a1 and if matched writes several instruction sequences (including subtractions, branches, and returns) into the bootblock image, copies a null-terminated string from a local table to an offset within the block, and patches a word with a branch opcode.
- `patch_bootblock_trap_handler`: Compares a longword at offset -26822 from a1 against a magic constant and if it matches, adjusts a1 to point there, writes opcode bytes 20081 (nop) and 28673 over the entry at offset 2376 of that structure, then constructs a small trampoline consisting of a jsr instruction to a nearby address followed by nop and rte opcodes.
- `patch_trap_handler_table`: Checks whether a longword at offset 2376 of a structure matches a specific magic value, and if so patches several entries in that structure with JSR/RTS stubs pointing to small helper routines.
- `return_constant_6`: Returns the constant 46081 in d0 to the caller without any other effect.
- `return_constant_7`: Returns the constant 16223 in d0 to the caller without any other effect.
- `frag_move_ext_rts`: Short code fragment that copies 65535 to the memory at an offset from a4, then copies an address to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then sign-extends d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `install_custom_exception_handler`: Saves all registers, reads the current vector at offset negative 406 from the Amiga executive base pointer stored at system variable 4, stores that old vector into a local table entry, replaces the vector with the address of this routine, sets bit 1 of the CIAA Port A register at address a fixed address, restores all registers, and returns.
- `patch_continue_screen_handlers`: Checks a magic value at offset 124 of a structure in a1 and if it matches writes a word constant there; then checks a second magic value at a negative offset from a1, and if that matches, writes several instruction-word constants into the structure, copies a null-terminated string from a local table to an offset within the structure, and writes a final word constant.
- `patch_secondary_handler_entry`: Checks a magic value at a negative offset from a1 and if it matches, writes a long constant at offset 5b16 of the same structure, then patches a location by writing a JSR opcode (20153), the address of another routine, and an RTS-and-JSR pair (a fixed address).
- `patch_handler_table_entries`: Checks a magic value at offset 2376 of a structure reached through a global pointer chain, and if it matches, writes two long constants at offsets 3650 and 1422, then patches three locations within the same structure by writing a JSR opcode (20153), a handler address, and an RTS opcode (20081) at offsets 28, negative 942, and 202 relative to offset 2376.
- `return_constant_8`: Returns the constant 46081 in d0 to the caller without any other effect.
- `return_constant_9`: Returns the constant 16223 in d0 to the caller without any other effect.
- `frag_move_ext_rts_2`: Short code fragment that copies 65535 to the memory at an offset from a4, then copies an address to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then sign-extends d0, then returns.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies 18800 to d1, then loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.
