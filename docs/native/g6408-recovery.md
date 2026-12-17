# Game 6408 (Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06408). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802240 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 120 of 120 named (0 author symbols), 120 of 120 described (68 by rule, 39 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 27 of 27 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1921 of 1921 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2057 |
| code | 5886 |
| data | 1041068 |
| padding | 4173 |
| unused | 749056 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 458 | 12 |
| db | 2 | 211 | 13 |
| joy_acc-handler | 3 | 276 | 23 |
| 9 | 1 | 2 | 1 |
| 9 | 1 | 2 | 1 |
| diskfont.library | 13 | 830 | 67 |
| Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 1 of 2).adf:bootblock | 1 | 16 | 1 |
| logged disk load from Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 1 of 2).adf boot-block load | 1 | 126 | 2 |

## Cases handled

- Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy]/Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy]/Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 1 of 2).adf:ddata: high-entropy data file (7.99 bits/byte), classified as packed data
- Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy]/Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 1 of 2).adf: the boot block reads 5632 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy]/Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 1 of 2).adf: 1 logged loads cover 0 bytes of the image
- 1 packed track region(s), 900096 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_entity_and_copy_template_2`: Allocates an entity object via repeated allocation calls, populating fields at offsets 0 through 72 with values from lookup tables indexed by type and entity index, including a type byte stored at offset 32.
- `allocate_entity_and_copy_template`: Reads a type byte from a template table indexed by an entity index, stores it at offset 20 of the object in a1, computes a source pointer, then calls two dispatch routines via a5 (command 4 and command 92) to allocate memory.
- `initialize_entity_from_template_2`: Initializes an entity slot in the object table pointed to by a0 using template data from the structure in a1: stores a type byte of 10, copies animation frame bytes from the source table into the entity's frame array in a loop indexed by a counter, sets up linked-list pointers and child references between entity slots, and calls a helper routine to finalize additional entity properties.
- `initialize_entity_from_template`: Initializes an entity slot in the object table pointed to by a0 using template data from the structure in a1: stores a type byte of 10, copies two fields from a source entry indexed by offset 56 into the destination entry indexed by offset 52, clears a field at offset 12, and stores a value from offset 68.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `initialize_map_object_entry_2`: Stores the value at offset 64 of the object in a1 into offset 108, then dispatches command 92 with parameters from offsets 48, 52 and a constant 800 to register the object in a map grid cell.
- `initialize_map_object_entry`: Stores an object pointer into a map grid cell computed from offsets 36 and 40, then calls two dispatch routines with command 92 to register the object in resource tables.
- `free_object_and_release_resources`: Calls a dispatch routine (via a5) with command 152 and then 140, stores the result into offset 128 of the object in a1 and copies the object's type field to offset 132.

### db

- `install_self_modifying_patch`: Checks whether a global flag already holds a four-byte magic constant; if not, it sets that flag, reads the original value stored at offset negative 124 of the structure pointed to by the system base pointer, then copies 28 longwords from its own code into a buffer at absolute address 512 and overwrites the saved slot with that buffer address.
- `frag_cmpi_bgt_move_movea_bne_bra`: Short code fragment that compares the top of the stack with 208, then branches if the comparison was greater, then copies a0 to the stack, then copies the memory at an offset from a7 to a0, then compares the memory at a0 with an address, then branches if the last result was not zero, then copies 65535 to the memory at an offset from a4, then jumps to another point in the code.
- `validate_signature_and_store_context`: Compares the longword at a0 against a four-byte signature constant and branches away if it does not match.
- `decrypt_xor_chain_and_patch_memory`: Opens a file via a dos.library helper, reads two 4-byte header values for row count and column count, then reads all longword data entries in a loop.
- `frag_lea_adda_rts`: Short code fragment that loads the address of a location in the code into a4, then adds 32924 to a4, then returns.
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
- `process_joyacc_input_and_score`: Adds a per-frame delta to a 32-bit score counter at offset 24 of the structure, wrapping it modulo one million and incrementing a lap counter at offset 20 on overflow.
- `poll_fire_button_and_reset_state`: Reads bit 7 of the CIAA_PRA hardware register to detect the fire button state and stores it at offset negative four of the structure in a5.
- `frag_move_or_beq_moveq_bra`: Short code fragment that copies 255 to d0, then copies d0 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then merges 32768 into d0, then branches if the last result was zero, then loads 0 into d0, then jumps to another point in the code.
- `initialize_data_structures`: Stores several values into a memory block and initializes fields of a nested structure reached through a pointer, then calls three other routines before setting a flag at offset 8 of the input structure to 1 and returning zero.
- `process_indirect_list`: Calls another routine, stores a value from offset 16 of its argument into a global variable, then repeatedly calls a third routine with the pointer at offset 4 of the argument until it returns zero, after which it clears the long at offset 8 and calls yet another routine.
- `frag_movea_movem_move_jmp`: Short code fragment that copies the top of the stack to a0, then saves registers on the stack, then copies a0 to the stack, then jumps to another point in the code.
- `frag_movea_movem_jmp`: Short code fragment that copies the top of the stack to a0, then restores saved registers from the stack, then jumps to the address in a0.
- `clear_block_and_call_exec`: Calls another routine, then zeroes fourteen longs starting at a global buffer address using a counted loop, stores the stack pointer and exec base into that block, tests bit 4 of the exec base flags, and conditionally calls Supervisor via offset minus 30 of the exec base.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `compute_absolute_signed_division`: Saves registers d1 and d4 on the stack, then takes the absolute value of d0 by negating it if negative and incrementing a sign counter in d4.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32bit_by_16bit`: Saves registers d2 and d3, then checks whether the high word of the divisor in d1 is zero; if so it performs two successive 16-bit unsigned divisions to divide the 32-bit value in d0 by the 16-bit divisor, otherwise it branches to a shift-and-subtract long division loop.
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
- `open_library_and_init_handle`: Saves the incoming library base and old pointer in global variables, then opens dos.library and graphics.library via OpenLibrary using string references at offsets 280 and 292 from the program counter.
- `close_library_and_free_memory_block`: Library code that first calls a routine through the library base in a global pointer with the address of a global data block in a1.
- `unload_segments_and_unlink_entries`: Library code that walks a linked list starting from the pointer at offset 42 of the structure in a6.
- `close_font_and_free_memory`: Library routine that checks two fields at offsets 38 and 40 of the structure in a6; if both indicate closure is allowed, it calls CloseLibrary twice via the exec base for two stored handles, then calls FreeMem with a computed size, and finally unlinks the node from a doubly linked list by patching forward and backward pointers.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bclr_addq_move_rts`: Short code fragment that clears bit 7 of the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then copies a6 to d0, then returns.
- `frag_subq_beq_btst_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `collect_font_entries_into_buffer`: Fills an output buffer with font entry descriptors by iterating a linked list of font nodes and reading disk font files, writing each entry's type tag, name pointer, size, and style flags into 10-byte records and incrementing the entry count at the start of the buffer.
- `parse_font_directory_entries_2`: Iterates through font directory entries linked via offsets, calculating string lengths and copying character data into a memory buffer pointed to by a6.
- `copy_font_data_emit_entry`: Copies bytes one at a time from the source buffer pointed to by a1 into a data area whose base address is stored at offset -4 of the structure in a6, advancing the byte counter d3 and looping back until all bytes (counted in d4) are copied.
- `load_disk_font_entries`: Allocates a 260-byte buffer, opens and locks a font file from the FONTS: directory, reads disk sectors into the buffer, then iterates over font records checking for a dot in the filename and validating against known extensions.
- `read_diskfont_records`: Reads disk sectors sequentially, copying font data bytes into a buffer tracked by a pointer at offset negative four from a6, then parses records with a type tag of 3840 and builds glyph descriptor entries of five words each into an output table pointed to by a2, incrementing a count at a4.
- `copy_font_bytes_and_read_records`: Copies bytes one at a time from a source pointer into a buffer at an offset tracked by d3, incrementing the counter each byte until it reaches a limit in d4.w; when the limit is reached it calls a routine to read a 4-byte record, checks that the read returned 4 bytes and that the first word of the record equals 3840, and if so resets the byte counter to zero to begin copying again.
- `parse_font_directory_entries`: Loops reading 260-byte directory entries from a file via a read stub, and for each entry whose size equals 260 bytes copies a 10-byte record (type word set to 2, plus fields from the local frame) into an output buffer pointed to by a2, advancing the pointer by 10 bytes and incrementing a count.
- `allocate_and_negate_result`: Calls two subroutines with arguments from a local variable and a register, then allocates 260 bytes of memory via another subroutine using a size constant of 260 and a pointer in a3.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `compute_diskfont_offset`: Computes a font offset from the 16-bit value at offset 256 of the second structure minus the value at offset 4 of the first, scaling by 64 or -256 and adding 32767.
- `apply_xor_masked_table_offsets`: Scales d2 left by 8 bits and subtracts it from d5, then XORs bytes at offsets 6 and 7 of the structure in a0 with bytes at offsets 258 and 259 of the structure in a1 to form two mask values.
- `accumulate_scaled_table_offsets`: Subtracts a long value indexed by d6 (d6 doubled as word offset) from one of two tables into d5, then tests whether the AND of d3 and d4 is nonzero; if so it checks a flag byte at offset 259 of the structure in a1 to decide whether to subtract a second table entry for the same index.
- `compute_scaled_offset_subtract`: Multiplies d6 by 2, uses the result as an index into a table at absolute address 48, and subtracts the fetched long value from d5.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `load_diskfont_from_filename`: Copies a 7-byte filename from a parameter structure into a local buffer, then calls load_and_parse_diskfont_file to parse it.
- `load_and_parse_diskfont_file`: Opens a file by name, locks it, reads a 4-byte header containing a font entry count, then allocates memory for that many entries of 260 bytes each and reads the full font data.
- `frag_clr_moveq_movea_bra`: Short code fragment that clears the memory at an offset from a6, then loads 255 into d3, then clears d7, then copies d7 to a2, then jumps to another point in the code.
- `scan_font_entries_register_matching`: Iterates over an array of 260-byte font entries indexed by a counter, calling a comparison routine on each entry and tracking the one with the highest score in a local variable.
- `frag_move_jsr_ext_mulu_movea_adda_clr_a`: Short code fragment that copies a0 to the stack, then calls another routine, then copies d3 to d2, then sign-extends d2, then multiplies d2 by 260 (unsigned), then copies d2 to a0, then adds d5 to a0, then clears the memory at an offset from a0, then adds 4 to a7, then jumps to another point in the code.
- `clears_entry_and_frees_resources`: Clears a 16-bit field at offset 256 within a 260-byte entry indexed by d3, then if the index is negative calls several subroutines to free associated resources and returns the value stored at offset minus-4 from a6.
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
- `search_byte_backwards_in_buffer`: Library routine that saves registers d2 and d3, retrieves a buffer pointer from the stack and a byte value from offset 19 of the stack frame, calls another routine to get a length, then scans backwards from the end of the buffer comparing each byte to the target; it returns the address of the matching byte or zero if no match is found.
- `frag_subq_bra`: Short code fragment that subtracts 1 from a0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `check_filename_for_path_separators`: Takes a filename pointer as input and searches it for a forward slash character (decimal 47) or a colon character (decimal 58) by calling a search routine twice.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 1 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### logged disk load from Dragons Breath (1990)(Palace)[cr Trilogy][f save Trilogy](Disk 1 of 2).adf boot-block load

- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.
