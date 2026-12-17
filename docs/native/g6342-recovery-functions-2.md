# Game 6342 (mind walker (1986)(synapse)): code recovery summary

## Functions (part 2 of 2)

### info.library
(continued)

- `frag_move_jsr_moveq_cmp_lea_bne_bra`: Short code fragment that copies an address to the stack, then copies a fixed memory address to the stack, then copies d3 to the stack, then calls the routine whose address is in a2, then loads 255 into d2, then compares d2 with d0, then loads the address of the memory at an offset from a7 into a7, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `allocate_record_or_zero_result`: Pushes -1, a pointer loaded from a fixed global address at offset 204, and the value in d3 onto the stack, then calls an allocation routine via the function pointer in a2.
- `allocate_single_typed_record`: Pushes -1, a pointer loaded from a fixed global address at offset 204, and the value in d3 onto the stack, then calls an allocation routine via the pointer in a2.
- `function_epilogue_27`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `iterate_and_match_child_records`: Reads a byte at offset 15 of a substructure pointed to by offset 86 of the argument structure, shifts 1 left by that value into d4, then loops calling an allocation routine on the child pointer at offset 86.
- `function_epilogue_28`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_movea_move_cmpa_blt_bgt_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a2 to d3, then copies the memory at an offset from a2 to a0, then compares a0 with 64, then branches if the comparison was less, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_cmpa_blt_bgt_bra`: Short code fragment that compares a0 with 8, then branches if the comparison was less, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_cmpa_blt_bgt_bra_2`: Short code fragment that compares a0 with 2, then branches if the comparison was less, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_cmpa_bne_bra`: Short code fragment that compares a0 with 4, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmpa_bne_bra_2`: Short code fragment that compares a0 with 32, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmpa_blt_bgt_bra_3`: Short code fragment that compares a0 with 256, then branches if the comparison was less, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_cmpa_bne_bra_3`: Short code fragment that compares a0 with 512, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmpa_bne_bra_4`: Short code fragment that compares a0 with 1024, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_moveq_move_exg_cmpa_blt_bgt_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then exchanges d0 and a1, then compares a1 with 232, then exchanges d0 and a1, then branches if the comparison was less, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_exg_cmpa_blt_bgt_bra`: Short code fragment that exchanges d0 and a1, then compares a1 with 104, then exchanges d0 and a1, then branches if the comparison was less, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_exg_cmpa_bne_bra_4`: Short code fragment that exchanges d0 and a1, then compares a1 with 105, then exchanges d0 and a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_exg_cmpa_bne_bra_5`: Short code fragment that exchanges d0 and a1, then compares a1 with 233, then exchanges d0 and a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_jsr_addq_bra`: Short code fragment that copies d2 to the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_jsr_moveq_addq_bra`: Short code fragment that copies a2 to the stack, then calls another routine, then loads 0 into d0, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_moveq_movem_rts`: Short code fragment that copies d3 to the stack, then calls another routine, then adds 4 to a7, then copies a2 to the stack, then calls another routine, then loads 1 into d0, then adds 4 to a7, then restores saved registers from the stack, then returns.
- `execute_multiple_callbacks`: Library code that calls another routine or a global function pointer multiple times based on a condition checked against a global variable, then calls another routine with a specific pointer and constant, and finally calls another routine with a certain pointer and a constant.
- `format_permission_messages`: Reads a 32-bit flag value from offset 112 of the structure in d4 and calls a formatting routine four times, passing the set bits at positions 3, 2, 1, and 0 along with a pointer to a global variable.
- `format_permission_messages_2`: Builds a four-byte string '(4@4' on the stack, then checks whether the third argument is zero.
- `pass_formatted_message`: Passes a global variable and a parameter to a formatted output routine, then checks a byte and makes two further calls when it equals three.
- `frag_move_moveq_movea_adda_tst_beq_addq`: Short code fragment that copies the memory at an offset from a7 to d0, then loads 0 into d1, then copies d1 to a0, then adds d0 to a0, then tests the memory at a0, then branches if the last result was zero, then adds 1 to d1, then jumps to another point in the code.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `frag_movea_move_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies d0 to a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_move_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then loads 0 into d1, then jumps to another point in the code.
- `copy_bytes_loop`: Copies bytes one at a time from the source in address register A1 to the destination in A0 until the index in data register D1 reaches the count in D0, copying at least one byte.
- `compare_null_terminated_strings_2`: Loads two pointers from the stack into a1 and a0, then loops comparing bytes: if either byte is zero it exits, otherwise it compares them and branches out on mismatch.
- `compare_characters`: Library code that compares the byte at the source pointer in a0 with the byte at the pointer in a1, setting the result register to one when they match and zero otherwise.
- `get_string_length`: Library code that walks forward through the null-terminated string in a0, incrementing a counter for each byte, and returns the total count of bytes up to and including the terminator.
- `execute_library_calls`: Library code that loads four library bases from a global variable and calls their functions at offsets 30, 60, 240 and 342, passing the incoming parameters around the results.
- `execute_indirect_calls_3`: Makes an indirect call through a pointer stored in a global variable and then performs a second indirect call with a stack buffer and the incoming parameters, then returns.
- `copy_block_with_byte_count_prefix`: Saves registers d2 through d5, reads two longword arguments from the stack, multiplies one by 4 to form a byte count, loads that many bytes into a0, reads the first byte as a signed length, sets d2 to 1, and branches into shared copy logic.
- `move_memory_block`: Library code that copies a block of memory from the source pointer to the destination pointer, advancing both until the counter reaches the length, then writes a zero byte at the end.
- `populate_record_and_allocate_entry`: Copies multiple fields from stack arguments into two output structures pointed to by a0 and a2, setting word and longword values at various offsets including clearing several fields and storing constants 10, 1, and 4.
- `call_library_function_fixed`: Pushes a zero longword and the library base in a3, then pushes a pointer loaded from a global structure at offset 62 and calls the library vector at offset minus 168.
- `dispatch_indirect_calls`: Library code that reads a function pointer from offset 50 of the structure in a0 and calls it with the incoming parameters, then makes two further calls using different arguments, and returns.
- `icon_library_format_string_via_rawdofmt`: Saves a2-a4/a6, loads format string and argument pointer from the stack, loads a format template from pc-relative memory, calls exec RawDoFmt through a6, then restores registers and returns.
- `tiny_move_rts_4`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `call_library_vector_36_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_72_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.

### version.library

- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `store_library_pointers`: Stores the 32-bit value from register a6 at offset 34 of the structure pointed to by register d0 and stores the 32-bit value from register a0 at offset 38 of the same structure, then returns.
- `increment_counter_and_clear_flag`: Increments the 16-bit value at offset 32 of the structure pointed to by register a6 and clears bit 3 of the byte at offset 42 of the same structure, then returns the structure pointer in register d0.
- `frag_moveq_subq_bne_btst_beq_bsr_rts`: Short code fragment that loads 0 into d0, then subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then returns.
- `frag_movem_movea_tst_beq_bset_moveq_bra`: Short code fragment that saves registers on the stack, then copies a6 to a5, then copies the memory at an offset from a5 to a6, then tests the memory at an offset from a5, then branches if the last result was zero, then sets bit 3 of the memory at an offset from a5, then loads 0 into d0, then jumps to another point in the code.
- `call_two_functions_and_return_value`: Loads a 32-bit value from a structure, calls two routines via pointers in the library, and returns the loaded value.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.

### diskfont.library

- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `open_library_initialize_font`: Saves the caller's library pointer, switches to the new library in d0, opens two libraries by name via OpenLibrary, and on success initializes a linked-list node at offset 42 of the structure before returning it; otherwise closes any opened library and returns zero.
- `close_library_and_free_memory`: Calls CloseLibrary on the library base stored in a global variable at offset 8 of d2, then computes a size from word fields at offsets 16 and 18 of the structure in a6 and calls FreeMem via the library vector at offset -210.
- `unlink_nodes_and_unload_segments`: Loops through a linked list starting at offset 42 of the structure in a6, checking each node's word field at offset 84 for a value not greater than zero.
- `free_font_node_and_unlink`: If fields at offsets 38 and 40 of the structure in a6 are zero, frees two global pointers via CloseLibrary, then frees the font buffer via FreeMem using offset 16 as start and offset 18 as size, then unlinks the node from its doubly-linked list by patching prev and next pointers.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bclr_addq_move_rts`: Short code fragment that clears bit 7 of the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then copies a6 to d0, then returns.
- `frag_subq_beq_btst_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `populate_font_glyph_entries`: Populates an output glyph entry array by iterating over font character descriptors.
- `build_font_glyph_entries`: Iterates over a linked list of font character descriptors, computing each string length by scanning for a null terminator, then copies glyph data byte-by-byte into a work buffer pointed to by a global pointer in a6 while decrementing a remaining-space counter at offset -4 from a6 and a size budget in d2 (reduced by string length plus 10 per entry).
- `copy_bytes_build_glyph_entries`: Copies bytes one at a time from a source buffer in a1 into a work buffer pointed to by a global pointer in a6, incrementing a byte counter in d3 each time.
- `load_font_from_disk`: Opens a font file from disk, reads its glyph records into a buffer, and copies individual glyph data entries into an output structure while decrementing a remaining-space counter, returning the shortfall if negative or zero otherwise.
- `read_diskfont_glyph_records`: Reads 4-byte records from disk into a buffer at offset -12 of the frame, checking for a record type of 3840; if matched, iterates over glyph entries reading 260-byte blocks and copies each valid entry (type byte, data pointer, two size fields) as a 5-byte record into an output table pointed to by a2, incrementing a count in a4.
- `copy_bytes_and_read_glyphs`: Copies bytes one at a time from a source pointer into a buffer at an offset tracked by d3, looping until the count in d4.w is reached.
- `read_font_header_and_glyph_table`: Loops reading 260-byte blocks from a file descriptor, parsing each block as a font glyph entry: stores a type value of 2, a long word from offset negative-4 and a word from offset negative-16 of the header area into a 10-byte output record at the pointer in a2, then increments an index counter at a4.
- `call_helpers_and_negate_result`: Calls three subroutines in sequence, passing a pointer from the stack frame, a register value, and a constant 260 with a register argument.
- `function_epilogue_29`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `compute_glyph_width_adjustment`: Computes a width adjustment for a font glyph by subtracting the style descriptor's character-width field at offset 4 from the glyph's height word at offset 256, adding 32767 as a base, then looping over 7 bit positions to XOR style bytes at offsets 6 and 7 of the descriptor against the glyph's style bytes at offsets 258 and 259, subtracting per-bit width values from a global table for each differing set bit.
- `accumulate_glyph_bitmask_widths`: Subtracts the high byte of d2 shifted left by 8 from d5, then XORs style bytes at offsets 6 and 7 of the structure in a0 with mask bytes at offsets 258 and 259 of the structure in a1.
- `accumulate_font_glyph_bitmask_widths`: Iterates over up to 7 glyph columns (d6 from 0 to 6), accumulating into d5 the widths looked up from one of two tables selected by a style byte at offset 259 of the structure in a1, using bitmask tests on d3 and d4 to decide which table to index.
- `compute_scaled_offset_value`: Multiplies d6 by 2, uses the result as an index into a table at absolute address 48, subtracts the fetched word from d5, doubles d3, and increments d6.
- `function_epilogue_30`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `load_font_entry_from_disk`: Copies an 8-byte font name from the input parameter into a local buffer, locks the file via a helper routine, then parses the font header to extract width and style bytes at offsets 20 through 23.
- `load_and_parse_font_file`: Opens a font file by locking it and reading its header, then reads all font entries (each 260 bytes) into an allocated memory buffer.
- `frag_clr_moveq_movea_bra`: Short code fragment that clears the memory at an offset from a6, then loads 255 into d3, then clears d7, then copies d7 to a2, then jumps to another point in the code.
- `scan_font_table_for_widest_entry`: Iterates over an array of 260-byte font entries indexed by a counter, calling a comparison routine on each entry to find the one with the largest value and tracking its index.
- `frag_move_jsr_ext_mulu_movea_adda_clr_a`: Short code fragment that copies a0 to the stack, then calls another routine, then copies d3 to d2, then sign-extends d2, then multiplies d2 by 260 (unsigned), then copies d2 to a0, then adds d5 to a0, then clears the memory at an offset from a0, then adds 4 to a7, then jumps to another point in the code.
- `clears_font_entry_and_releases_resources`: Clears a 16-bit word at offset 256 of a font entry computed from d3 scaled by 260 added to d5, then if d3 is negative calls several subroutines with arguments from the stack frame via a6, and conditionally calls another subroutine when a non-zero pointer differs from the value stored at offset minus 4 in the frame.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem_2`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_2`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_move_movea_tst_beq_addq_bra`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d2, then tests the memory at a0, then branches if the last result was zero, then adds 1 to a0, then jumps to another point in the code.
- `frag_move_jsr_addq_rts_8`: Short code fragment that copies d2 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d2, then returns.
- `frag_movea_moveq_tst_beq_addq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_cmp_bne_tst_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_subq_movea_cmp_ble_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then subtracts 1 from a1, then copies a1 to a0, then compares d0 with the memory at a0, then branches if the comparison was less or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_8`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_beq_cmp_bne_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_bra_7`: Short code fragment that adds 1 to a0, then jumps to another point in the code.
- `return_constant_9`: Returns the constant an address in d0 to the caller without any other effect.
- `search_buffer_backward_for_byte`: Calls another routine to get a size, then computes a pointer one byte before the end of the buffer by subtracting 1 from the size and adding it to the base address.
- `frag_subq_bra`: Short code fragment that subtracts 1 from a0, then jumps to another point in the code.
- `function_epilogue_31`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `check_string_for_separators`: Tries to look up the input string in a table first by the forward-slash character (decimal 47) and then by the colon character (decimal 58), calling another routine for each lookup.
- `function_epilogue_32`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts_9`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Mind Walker (1986)(Synapse).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_144`: Library stub: loads a library base from a global variable and calls the library function at offset minus 144 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_66_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_78_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_210_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_408_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `divide_two_signed_values`: Takes two 32-bit signed values in d0 and d1, returning zero if either is zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `multiply_two_signed_32bit_values`: Multiplies two 32-bit signed values from d0 and d1 using word-based partial products with mulu.w and swap instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `divide_with_sign_correction`: Performs a 32-iteration long division loop shifting bits from d0 into d2 and subtracting the divisor in d1 when possible, using dbra on d3 as the counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `multiply_32bit_with_word_ops`: Multiplies two 32-bit signed values from d0 and d1 using word-based partial products with mulu.w, swap, and add instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `divide_loop_with_sign_fixup`: Runs a 32-iteration long division loop starting with a counter already set in d3, shifting bits from d0 into d2 and subtracting the divisor in d1 when possible.
- `frag_clr_movem_rts`: Short code fragment that clears d1, then clears d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `multiply_signed_32bit_values`: Calculates the product of two 32-bit values while handling sign bits and returns the result in two registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `divide_loop_entry_no_setup`: This is the inner loop body of a long division routine, entered at the loop head without setting up the counter.
- `frag_clr_movem_rts_2`: Short code fragment that clears d1, then clears d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `multiply_signed_32bit_values`: Calculates the product of two 32-bit values while handling sign bits and returns the result in two registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_movem_rts_3`: Short code fragment that clears d1, then clears d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_vector_84_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `call_library_vector_90_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
