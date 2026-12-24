# Game 5915 (bermuda project (1987)(mirrorsoft)[cr ccs]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05915). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910578 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 26 raw-word lines |
| Functions named and described | pass, 379 of 379 named (0 author symbols), 379 of 379 described (171 by rule, 168 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1263 of 1263 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6319 of 6319 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1973 |
| code | 20174 |
| data | 331725 |
| padding | 2210 |
| unused | 554496 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Run | 2 | 435 | 12 |
| type | 2 | 117 | 2 |
| add21k | 2 | 26 | 1 |
| narrator.device | 3 | 3782 | 268 |
| Bermuda Project (1987)(MirrorSoft)[cr CCS].adf:BermudaProject | 2 | 148 | 5 |
| Bermuda Project (1987)(MirrorSoft)[cr CCS].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1571 | 59 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 208 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 2 |

## Cases handled

- runtime segment an address (play-deep-opus5915-mrdlu): 1044 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-opus5915-mrdlu): 78 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- RAMSCAN: 2 confirmed routine segment(s) from the run-end RAM image, 82 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `populate_object_fields_from_tables`: Sets a bit in a flag byte at offset 0 of the structure in a1 based on a value in d0, then populates fields across the object from offsets 4 through beyond 80 by reading type bytes and data from template tables indexed via values stored in the object.
- `allocate_object_and_copy_fragment`: Reads a type byte from a table indexed by the object index (shifted left by 2) stored at offset 0 of the structure in a1, stores it at offset 20 and computes an entry address at offset 24, then calls two system routines via a function pointer table to allocate memory of 88 bytes.
- `copy_fragment_bytes_to_buffer`: Computes an output offset from field 12 of the structure in a1 plus 11, stores it at offset 16, then loops copying bytes from the source buffer in a0 (indexed by field 24) into a destination table in a0 scaled by four.
- `initialize_fragment_entry_fields`: Writes a type byte of 10 into a table entry indexed by two offsets from the structure in a1, sets a value of 4 at another entry, copies two longwords from an entry indexed by offset 56 to the entry indexed by offset 32, clears a longword at offset 12 of that entry, and stores the longword at offset 64 into offset 16.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `allocate_object_and_initialize_fields`: Stores a value from offset 60 into offset 104 of the object in a1, then calls an indirect routine via a5 with parameters including constant 88 and 800 to allocate a resource, storing the result at offset 28.
- `initialize_object_and_allocate_resources`: Stores a pointer into a computed slot of an array, allocates two resources via function pointers from a table, then initializes multiple fields of the object in a1 including clearing counters and storing values at offsets 88 through 120.
- `free_object_and_clear_resources`: Calls two system routines via a function pointer table, stores returned values into fields at offsets 124 and 128 of the object in a1, then calls another routine with four coordinate-like fields from offsets 88 through 100.

### type

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at a field indexed by each entry's second word.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### add21k

- `initialize_libraries_and_cleanup`: The routine calls library functions via base pointers, writes a byte through a pointer chain, and then calls additional library functions before returning.

### narrator.device

- `initialize_narrator_device_structure`: Calls exec.MakeLibrary to create the device node of size 780 decimal bytes, then initializes its embedded link nodes and stores the ExecBase pointer at offset 164 and the open tag data from a0 at offset 252.
- `frag_movem_tst_beq_moveq_bra`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was zero, then loads 251 into d0, then jumps to another point in the code.
- `open_audio_device_handle`: Tests whether the word at offset 32 of the device structure in a6 is zero; if nonzero it increments that counter and a global counter, then stores timing parameters into the request structure.
- `open_command_port_and_send_request`: Stores a command type byte of 5 and a pointer to a global data table into the command port structure at offset 168 of the device structure in a6, copies a value from offset 244 to offset 182, then calls library function negative-198 (OpenChannel) with parameters 2824 and 65538 through the Exec base saved on the stack.
- `update_device_state_fields`: The routine stores an input value into a structure, increments counters in the structure, copies a counter to another structure, writes several constant words and bytes to the second structure, and clears a flag bit in the first structure.
- `frag_move_bra_3`: Short code fragment that copies d0 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then jumps to another point in the code.
- `handle_io_request_flag_check`: Saves registers a3 and a6, loads the device pointer from offset 20 of the IO request in a1 into a3, then clears bit 0 of the byte at offset 30 of the request.
- `enqueue_io_request_on_list`: Compares a pointer at offset 24 of two structures; if they match it copies a status byte from the device structure into the request, splits it into low and high nibbles at offsets 46 and 47, clears a flag byte, and calls another routine.
- `enqueue_request_or_copy_status`: Tests bit 6 of a flag byte at offset 34 in the device structure; if clear and a status byte from the request in a1 differs from the current value at offset 70 of the structure pointed to by offset 248, it copies that status byte into the request, splits it into low and high nibbles stored at offsets 70 and 71, clears a flag byte at offset 31, and calls another routine.
- `copy_byte_and_split_nibbles`: Copies a status byte from one structure to another, splits it into low and high nibbles stored in two bytes, clears the request's flag byte, and calls a helper.
- `process_audio_device_queue`: Disables interrupts by writing to the custom chip interrupt enable register, increments a global counter at offset 294 of the executive base, then iterates through a linked list starting from a table pointer in a3.
- `frag_movea_subq_bge_move_jmp`: Short code fragment that copies a fixed memory address to a0, then subtracts 1 from the memory at an offset from a0, then branches if the comparison was greater or equal, then copies 49152 to a fixed memory address, then copies the top of the stack to a2, then jumps to another point in the code.
- `iterate_list_and_close_device`: Reads a value from offset 24 of the request packet in a1, then walks a linked list starting at offset 34 of the device structure in a6, comparing each node's field at offset 24 against that value and calling another routine when they match.
- `decrement_counter_and_close`: The routine decrements a counter in a structure and, when it reaches zero, calls library functions via a base pointer and optionally calls another routine.
- `frag_move_ble_cmpi_bgt_lsl_lea_movea_js`: Short code fragment that copies the memory at an offset from a1 to d0, then branches if the comparison was less or equal, then compares d0 with 8, then branches if the comparison was greater, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then returns.
- `frag_movem_movea_lea_tst_beq_bset_moveq`: Short code fragment that saves registers on the stack, then copies a6 to a3, then copies a fixed memory address to a6, then loads the address of the memory at an offset from a3 into a0, then tests the memory at an offset from a3, then branches if the last result was zero, then sets bit 5 of the memory at an offset from a0, then loads 0 into d0, then jumps to another point in the code.
- `unlink_node_and_free_buffers`: Calls the library function at offset -288 with a pointer to offset 72 of the structure in a3, then unlinks a doubly-linked list node by patching forward and backward pointers.
- `dispatch_io_request_command`: Sets the action field of the IO request in a1 to 5, sets bit 6 and clears bit 0 of the flags byte at offset 30, then dispatches on the command word at offset 28 (values 1, 2, 6, 7, or 8) to different handlers.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `clear_flag_and_invoke_subroutines`: Clears bit 6 of a byte at offset 34 of the structure in a0, writes the word value 7 to offset 28 of a sub-structure at offset 168 of the device structure in a6, and sets bit 0 of a byte at offset 30 of that same sub-structure.
- `set_flags_and_invoke_handler`: Sets bit 6 of a byte at offset 34 of a structure in a0, writes a word to offset 168 of a structure in a6, sets bit 0 of a byte at offset 30 of a structure in a1, calls a handler via a base pointer, clears a byte at offset 31 of a structure in a1, and calls another routine.
- `set_flag_then_clear`: Sets bit 7 in a byte at offset 34 of a structure, calls two other routines, and then clears bit 7 in the same byte.
- `set_flag_clear_byte_then_call`: Sets bit 7 in a byte at offset 34 of a structure, calls another routine, clears bit 7, clears a byte at offset 31 of a second structure, and calls another routine.
- `abort_all_pending_requests`: Checks whether a long at offset 772 of the device structure in a6 is nonzero; if so it loads it into a1 and calls another routine.
- `decrement_counter_and_set_global`: Decrements the interrupt nesting count in the global area and, if the previous value was less than one, writes the enable value to the interrupt control register.
- `disable_interrupts_and_check_pointer`: Disables interrupts by writing 16384 to the interrupt enable register, increments a global byte counter, then compares a pointer at offset 492 of the structure in a3 with a1 and branches if they differ.
- `frag_movea_move_beq_cmpa_bra`: Short code fragment that copies the memory at a0 to a0, then copies the memory at a0 to d0, then branches if the last result was zero, then compares a1 with a0, then branches if the last result was zero, then copies d0 to a0, then jumps to another point in the code.
- `unlink_node_and_disable_interrupts`: Unlinks a doubly-linked list node by patching the forward pointer of the first element to point past it and the backward pointer of the next element back, then writes a mask with bit 15 clear to offset 31 of the structure in a1.
- `decrement_counter_and_set_global_2`: Decrements a byte counter held in a structure and, if the previous value was less than one, writes a constant to the interrupt enable register, as recorded in the facts.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_bsr_rts`: Short code fragment that copies 249 to the memory at an offset from a1, then calls another routine, then returns.
- `frag_clr_bsr_rts`: Short code fragment that clears the memory at an offset from a1, then calls another routine, then returns.
- `frag_lea_bclr_move_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then clears bit 0 of the memory at an offset from a0, then copies 0 to the memory at an offset from a1, then calls another routine, then returns.
- `validate_io_request_parameters`: Saves registers, stores the IO request pointer into the unit structure at offset 228, then calls another routine via a jump table.
- `frag_cmpi_bgt_move_bge_moveq_bra`: Short code fragment that compares d1 with 400, then branches if the comparison was greater, then copies d1 to the memory at an offset from a5, then copies the memory at an offset from a2 to d1, then compares d1 with 65, then branches if the comparison was greater or equal, then loads 234 into d3, then jumps to another point in the code.
- `frag_cmpi_bgt_move_beq_moveq_bra`: Short code fragment that compares d1 with 320, then branches if the comparison was greater, then copies d1 to the memory at an offset from a5, then copies the memory at an offset from a2 to d1, then compares d1 with 0, then branches if the last result was zero, then compares d1 with 1, then branches if the last result was zero, then loads 232 into d3, then jumps to another point in the code.
- `frag_move_cmpi_beq_moveq_bra`: Short code fragment that copies d1 to the memory at an offset from a5, then copies the memory at an offset from a2 to d1, then compares d1 with 0, then branches if the last result was zero, then compares d1 with 1, then branches if the last result was zero, then loads 233 into d3, then jumps to another point in the code.
- `frag_move_cmpi_bge_moveq_bra`: Short code fragment that copies d1 to the memory at an offset from a5, then copies the memory at an offset from a2 to d1, then compares d1 with 5000, then branches if the comparison was greater or equal, then loads 231 into d3, then jumps to another point in the code.
- `frag_cmpi_bgt_move_bge_moveq_bra_2`: Short code fragment that compares d1 with 28000, then branches if the comparison was greater, then copies d1 to the memory at an offset from a5, then copies the memory at an offset from a2 to d1, then compares d1 with 0, then branches if the comparison was greater or equal, then loads 230 into d3, then jumps to another point in the code.
- `process_speech_text_input`: Stores a command byte from d1 at offset 220 of the device structure in a5, initializes text buffer pointers and lengths from offsets 40 and 38 of the structure in a2, then calls a sequence of subroutines to process speech data including delimiter scanning, token attribute setting, rule matching with wildcards, and table accumulation.
- `process_io_request_cleanup`: Frees allocated memory buffers using offsets 40/54 and 44/58 of the device structure, then adjusts task priorities to 100 and 0 via FindTask and SetTaskPri.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bsr_rts_2`: Short code fragment that copies 0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1, then calls another routine, then returns.
- `find_delimiter_in_buffer`: Scans backward through the text buffer pointed to by offset 146 of the structure in a5, starting from the position stored at offset 150, looking for a comma or hyphen byte.
- `scan_buffer_for_space_byte`: Loads a long from offset 96 of the structure in a5 into d0, copies it to d1, shifts d1 right by 2 and subtracts it from d0 to compute an index.
- `frag_move_lsr_clr_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 right by 1, then copies d0 to the memory at an offset from a5, then clears the memory at an offset from a5, then jumps to another point in the code.
- `open_audio_channel_and_load_samples`: Clears two status bytes in the unit structure and two long fields in the channel structure, then fills an audio channel allocation structure with command 75, type 65, a frequency from the unit, a volume of 32, and a library pointer.
- `frag_move_jsr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a2, then copies 34 to d0, then copies 65537 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then loads 254 into d3, then jumps to another point in the code.
- `open_speech_unit_and_load_phoneme_table`: Initializes a speech IORB structure by setting its type to 4, storing a command name pointer, opening the audio device with unit minus one and saving the handle, then initializing an inline message port.
- `frag_move_add_mulu_jsr_tst_bne_bra`: Short code fragment that copies d0 to the memory at an offset from a2, then adds d0 to d0, then multiplies d0 by 68 (unsigned), then copies 65537 to d1, then calls another routine, then tests d0, then branches if the last result was not zero, then copies 254 to d0, then jumps to another point in the code.
- `copy_word_table_to_buffer`: Stores the buffer pointer in the unit, then copies a 34-word table from the unit into the buffer, writing each word to two places per iteration for a count taken from a mode byte.
- `frag_btst_andi`: Short code fragment that tests bit d0 of d2 (2 times in a row), then masks d3 with 2, then masks d3 with 3, then tests bit d1 of d4.
- `handle_io_and_free_resources`: Writes a byte and a word to a global variable, calls a routine via a global variable, conditionally calls two other routines via the same global variable, clears a word in the global variable and returns a combined value.
- `frag_tst_bgt_moveq_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the comparison was greater, then loads 0 into d3, then returns.
- `parse_narrator_command_stream`: Parses a two-byte command stream pointed to by a0, looking up each 16-bit code in a table of 110 word entries loaded from a PC-relative address.
- `frag_neg_addi_cmpi_blt_bne_adda_bra`: Short code fragment that negates d1, then adds 111 to d1, then compares d0 with 12288, then branches if the comparison was less, then branches if the last result was not zero, then adds d2 to a0, then jumps to another point in the code.
- `process_narrator_input_byte_2`: Looks up the input byte (d1) in a character attribute table indexed via a4, checking bits 27 and 26 for special handling such as backspace or line-feed.
- `process_narrator_input_byte`: Looks up the input byte (d1) in a character attribute table indexed via a4, checking bits 27 and 26 for special handling such as backspace or modifier logic, then stores the byte into buffers at a2, a3, and a6 at offset d3, increments d3, and updates a position counter stored at offset 150 of the structure in a5.
- `frag_cmpi_bne_bset_bra`: Short code fragment that compares d1 with 5, then branches if the last result was not zero, then sets bit 5 of an indexed entry from a6, then jumps to another point in the code.
- `frag_cmpi_bne_bset_bra_2`: Short code fragment that compares d1 with 6, then branches if the last result was not zero, then sets bit 4 of an indexed entry from a6, then jumps to another point in the code.
- `store_byte_and_advance_index`: Stores the byte from d1 into a buffer at the offset in d3, then increments d3 by one.
- `frag_movea_suba_cmpa_bge_clr_bra`: Short code fragment that copies a0 to a1, then subtracts the memory at an offset from a5 from a1, then compares a1 with the memory at an offset from a5, then branches if the comparison was greater or equal, then clears an indexed entry from a3, then clears an indexed entry from a6, then jumps to another point in the code.
- `empty_routine`: The routine contains four instructions and performs no observable operation; it ends immediately.
- `frag_moveq_move_bne_subq_bra`: Short code fragment that loads 0 into d0, then copies an indexed entry from a2 to d0, then branches if the last result was not zero, then subtracts 1 from d3, then jumps to another point in the code.
- `write_control_bytes_to_buffers`: Shifts d0 left by two, reads a longword from a table indexed by it, and tests bit 25; if set or if d3 is three or less, it skips writing.
- `frag_move_rts`: Short code fragment that copies d3 to the memory at an offset from a5, then copies 8 to the condition codes, then returns.
- `set_flags_based_on_table_lookups`: Loads pointers to two byte arrays and a lookup table, then iterates reading paired bytes from each array.
- `frag_andi_beq_ori_bra`: Short code fragment that masks d2 with 21504, then branches if the last result was zero, then merges 16 into the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_andi_beq_cmpi_bne_ori_bra`: Short code fragment that copies an indexed entry from a2 to d2, then masks d2 with 68608, then branches if the last result was zero, then compares the memory at an offset from a1 with 48, then branches if the last result was not zero, then merges 16 into the memory at an offset from a0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `scan_tokens_set_attribute_flags`: Scans a token buffer starting at offset 232 of the structure in a5, looking up each non-zero token byte (not 255) as an index into a table at a global address to read a 32-bit attribute word.
- `compute_fragment_span_length`: Computes a span length by subtracting d4 from d0, halving the result, adding it back to d4, and subtracting d2, storing the value in d5.
- `flush_pending_character_attributes`: Sets bit 7 on the attribute byte at the current position in the attribute buffer pointed to by a1, then propagates bit 4 of the attribute at position d4 into bit 5 of accumulated flags and ORs those flags across all remaining attribute bytes up to the text length in d0.
- `frag_move_sub_subq_bra`: Short code fragment that copies d0 to d5, then subtracts d2 from d5, then subtracts 1 from d5, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `match_rules_apply_wildcards`: Iterates over a rule table at offset 232 of the device structure, comparing each rule's three-byte pattern against a three-byte input from a6 using wildcard matching where a byte value of 255 matches any input.
- `match_and_apply_rule_entry`: Compares bytes at offsets 1 and 2 of the rule descriptor in a0 (skipping those equal to 255) against corresponding entries in the buffer at a1 indexed by d1, then calls a helper routine to validate or transform adjacent entries at offsets -2 through +2 relative to d1 in buffers a1 and a2, checking flag bits 6 and 7 of offset 3 in the descriptor.
- `frag_addq_move_cmpi_beq_bsr_bvc_rts`: Short code fragment that adds 1 to d1, then copies the memory at an offset from a0 to d3, then compares d3 with 255, then branches if the last result was zero, then calls another routine, then branches if the overflow flag is clear, then returns.
- `frag_btst_bne_bra`: Short code fragment that tests bit 5 of the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `test_bit_with_table_lookup`: Repeatedly looks up a word in a table indexed by a value, adjusts it according to bit flags in a byte of the input, and stops when the chosen bit is set in the result.
- `frag_movem_moveq_move_cmpi_blt_bra`: Short code fragment that saves registers on the stack, then loads 0 into d7, then copies the memory at an offset from a5 to d7, then compares d7 with 512, then branches if the comparison was less, then copies 2 to the condition codes, then jumps to another point in the code.
- `shift_bytes_and_clear_fields`: Increments the phoneme count, shifts the three arrays up by one entry from the computed position, then writes a byte from a register and two zero bytes at the new ends.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine (7 times in a row), then clears d0, then returns.
- `frag_movea_move_cmp_bne_rts`: Short code fragment that copies the memory at an offset from a5 to a6, then copies 255 to d1, then compares d1 with the memory at a6, then branches if the last result was not zero, then copies the memory at an offset from a5 to a6, then copies 160 to the memory at an offset from a6, then returns.
- `frag_clr_addq_bra`: Short code fragment that clears the memory at an offset from a6, then adds 8 to a6, then jumps to another point in the code.
- `check_sentinel_byte_at_offset`: Loads pointers to offsets 232, 1256, and 744 from the frame pointer in a5 into a0, a1, a2, and loads the address of a global table into a4, then zeroes d7 and d0.
- `handle_command_23_two_byte`: When the command byte equals 23, extracts the lower 6 bits from the current and previous bytes at a1, averages them by summing, dividing by 4 via a right shift, subtracting, then halving again, clears the lower 6 bits of both bytes with an AND against 192, ORs the computed value into both bytes, then advances a0, a1, and a2 each by 1 before branching to the main loop continuation.
- `encode_compressed_data_blocks`: Reads bytes from the buffer in a0 as an index into a table at a4, and when bit 7 of the fetched entry is set, extracts bits 1 through 5 from the byte at a1, writes them shifted right by one into both bytes at a1 and a1+1 (preserving the top two bits), then advances all three pointers a0, a1, and a2 by two and branches back to the loop head.
- `copy_and_modify_data_with_flags`: Tests bit 21 of d1 and exits if clear.
- `frag_btst_beq_ori_bra`: Short code fragment that tests bit 6 of d1, then branches if the last result was zero, then merges 6 into the memory at a2, then jumps to another point in the code.
- `frag_btst_beq_ori_bra_2`: Short code fragment that tests bit 5 of d1, then branches if the last result was zero, then merges 5 into the memory at a2, then jumps to another point in the code.
- `frag_ori_addq_bra`: Short code fragment that merges 4 into the memory at a2, then adds 1 to a2, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to a0, then adds 1 to a1, then adds 1 to a2, then jumps to another point in the code.
- `sum_nibbles_until_terminator`: Loops reading successive bytes from the buffer pointed to by a1 plus offset 488 of the structure in a5, accumulating the lower six bits of each byte into d0, and exits the loop when a byte equals 255.
- `allocate_memory_via_exec`: Stores d0 at offset 58 of the structure in a5, shifts it left by three and adds eight, then stores the result at offset 54.
- `frag_move_tst_beq_moveq_jsr_rts`: Short code fragment that copies d0 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then loads 0 into d1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a5, then returns.
- `decode_sprite_pixel_rows_2`: Reads a command stream from a buffer at offset 232 of the frame structure, using each non-255 byte as an index into a descriptor table to fetch planar pixel data and associated color/attribute bytes.
- `decode_sprite_pixel_rows`: Loops over a command stream read from the buffer in a1, using each byte as an index into a descriptor table at offset 12040 and three planar pixel tables spaced 128 bytes apart.
- `expand_planar_pixels_to_chunky`: Reads three bytes spaced 128 apart from a planar source table indexed by d0, combines them with an attribute byte in d6 (applying nibble interleaving when bit 4 of the flags at a2 is clear), and writes each resulting pixel as seven bytes into a chunky output buffer pointed to by a6, repeating for a count in d2.
- `interpolate_between_data_pairs`: Sets up pointers to control arrays and lookup tables, loads a base address from offset 40 of the structure in a5, reads a byte from one array masked with 63 and shifted left by three to compute an offset added to that base.
- `frag_lsl_move_btst_beq_andi_addq_bra`: Short code fragment that shifts d0 left by 2, then copies an indexed entry from a4 to d1, then tests bit 21 of d1, then branches if the last result was zero, then masks d1 with 11264, then branches if the last result was zero, then adds 1 to a0, then jumps to another point in the code.
- `interpolate_five_byte_entries`: For each command byte read from the stream in a0, looks up two boundary bytes via a table indexed by the upper bits of the command byte in a2, computes a signed linear interpolation factor from a weight table at a3, and writes five interpolated byte values into the buffer pointed to by a6 (advancing one byte per step).
- `interpolate_byte_pairs_in_buffer`: Loops over five-byte entries in the buffer pointed to by a6, reading a start byte at offset minus 8 and an end byte at offset 0.
- `frag_addq_bra_2`: Short code fragment that adds 1 to a6, then jumps to another point in the code.
- `parse_fragment_command_byte`: Reads a command byte from the fragment buffer at offset 232 of the device structure, masks it with 63 to index into a table pointed to by a6 (offset 40), then reads a control byte from a lookup table indexed by the previous command byte and checks whether the current command byte equals 255 to decide whether to return or branch onward.
- `check_fragment_word_bit_flags`: Reads a control byte from the table at a2 indexed by d7 and masks a byte from a1 with 3F to compute a new index.
- `compute_fragment_move_offsets`: Computes horizontal and vertical movement offsets for a fragment by comparing its source and destination coordinates against boundary values, clamping them to valid ranges, then writes zero-filled or sentinel-marked entries into an output buffer pointed to by a6.
- `frag_move_cmp_bge_bra`: Short code fragment that copies the memory at a0 to d7, then copies an indexed entry from a4 to d2, then compares d6 with d5, then branches if the comparison was greater or equal, then copies the memory at a0 to d7, then copies an indexed entry from a4 to d3, then jumps to another point in the code.
- `check_fragment_move_constraints_2`: Reads a size byte from offset 1 of the structure in a0 and looks up a value in a table indexed by it, then tests bit 30 of d0 and bit 2 of d1 to conditionally set flags or zero values.
- `check_fragment_move_constraints`: Tests bits 12, 9, 15, and 17 of input registers d7 and d1 as guard conditions, then reads a word from a table indexed by a byte at offset 1 in the structure pointed to by a0, masks it with a constant, and if nonzero sets bit 31 of d5.
- `frag_move_sub_moveq_bra`: Short code fragment that copies d0 to d4, then subtracts d2 from d4, then subtracts d3 from d4, then loads 0 into d1, then copies d2 to d1, then jumps to another point in the code.
- `clears_entry_and_stores_values`: Clears a word at the address in a6 and a byte at offset 2, then tests bit 31 of d0 and branches away if set.
- `frag_addq_dbra_moveq_move_bra`: Short code fragment that adds 8 to a6, then loops back while counting down d1, then loads 0 into d1, then copies d3 to d1, then jumps to another point in the code.
- `frag_clr_btst_bne_move_addq_dbra_bra`: Short code fragment that clears the memory at a6, then clears the memory at an offset from a6, then tests bit 31 of d5, then branches if the last result was not zero, then copies d6 to the memory at an offset from a6 (2 times in a row), then adds 8 to a6, then loops back while counting down d1, then adds 1 to a0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d1, then copies d0 to d1, then loads 0 into d4, then loads 0 into d3, then jumps to another point in the code.
- `filters_bytes_through_flag_table`: Reads bytes from three parallel buffers at offsets 232, 1256, and 744 of a structure in a5, using the first byte as an index into a global lookup table.
- `write_byte_to_three_pointers`: Stores one byte from a data register into the three memory locations pointed to by three address registers.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_move_cmp_beq_and_bra`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies 255 to d0, then copies 240 to d1, then compares d0 with the memory at a1, then branches if the last result was zero, then masks the memory at a1 (advancing a1) with d1, then jumps to another point in the code.
- `frag_lea_moveq_move_cmpi_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a0, then loads the address of the memory at an offset from a5 into a1, then loads the address of a fixed memory address into a4, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 255, then branches if the last result was not zero, then returns.
- `process_command_flag_stream`: Reads bytes from the command stream in a0 and looks up corresponding entries in a table indexed by those values via a4, setting bits 0, 1, and 2 on flag bytes pointed to by a1 based on bit tests of the table entries and command bytes.
- `set_flag_bits_from_command_byte`: Sets bit 0 of the byte at offset -1 relative to a1, then tests bit 7 of d1 and branches away if set.
- `scans_and_sets_flag_bits`: Sets bit 1 at offset 1 of the structure in a1, then iterates through a command stream from a0 indexed against a global table via a4.
- `frag_ori_bra`: Short code fragment that merges 4 into the memory at a3, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 1 into the memory at an offset from a1, then merges 2 into the memory at an offset from a1, then merges 4 into the memory at an offset from a1, then jumps to another point in the code.
- `compute_delta_from_divisor`: Divides the constant an address by an unsigned word at offset 28 of the structure in a5, masks the result to 16 bits and stores it at offset 32.
- `frag_andi_btst_bne_lsl_adda_bra`: Short code fragment that masks d0 with 63, then tests bit 0 of the memory at a2 (advancing a2), then branches if the last result was not zero, then shifts d0 left by 3, then adds d0 to a6, then jumps to another point in the code.
- `parse_compressed_rle_record`: Reads five bytes spaced 128 apart from a record pointed to by a3, extracts two 16-bit values by swapping adjacent bytes, divides a value at offset 32 of the structure in a5 by one of them and stores the result at offset 7 of the output buffer in a6.
- `frag_moveq_move_andi_btst_bne_lsl_add_b`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d0, then masks d0 with 63, then tests bit 1 of the memory at a2 (advancing a2), then branches if the last result was not zero, then shifts d0 left by 3, then adds d0 to d1, then jumps to another point in the code.
- `traverse_bitmaps_write_divisor_bytes`: Loops through two parallel bitstream buffers pointed to by a1 and a2, using six-bit values masked with 63 as octaword offsets to walk a bitmap in memory at a6, writing one byte computed by dividing the value at offset 32 of the structure in a5 by a divisor register (d3, d4, or d5) at each terminal node reached when bit 1 or bit 2 of the corresponding control byte is set.
- `frag_swap_add_move_divu_subq_bra`: Short code fragment that swaps the halves of d5, then adds d6 to d5, then copies the memory at an offset from a5 to d7, then divides d7 by d5 (unsigned), then copies d7 to the memory at an offset from a6, then subtracts 1 from a1, then subtracts 1 from a2, then jumps to another point in the code.
- `frag_movea_move_divu_addq_cmpi_beq_bra`: Short code fragment that copies the memory at an offset from a5 to a6, then copies the memory at an offset from a5 to d7, then divides d7 by 110 (unsigned), then adds 7 to a6, then compares the memory at a6 with 255, then branches if the last result was zero, then copies d7 to the memory at a6, then adds 8 to a6, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `load_context_and_check_byte`: Loads pointers into several fields of the structure in a5 (offsets 234, 1258, 746) and two global tables, builds a word in d2 by swapping the byte at offset 746 into the high word then overwriting the low byte with the byte at offset 1258, sets d0 to 32 and d5 to the byte at offset 234, then compares that byte to 255 and branches to another routine if not equal, otherwise returns.
- `frag_lsl_move_btst_bne_beq_moveq_bra`: Short code fragment that shifts d5 left by 2, then copies an indexed entry from a4 to d3, then tests bit 20 of d3, then branches if the last result was not zero, then tests bit 25 of d3, then branches if the last result was zero, then loads 24 into d6, then jumps to another point in the code.
- `frag_addq_bra_3`: Short code fragment that adds 1 to a1, then adds 1 to a0, then adds 1 to a3, then jumps to another point in the code.
- `apply_text_attribute_effects`: Tests multiple attribute flags in d2 and d3 against a character code read from offset 1 of the text buffer in a0, calling a helper routine with various effect codes (45, 27, 26, 22, 38) to apply font or display effects.
- `frag_btst_beq_moveq_bsr_bra`: Short code fragment that tests bit 12 of d7, then branches if the last result was zero, then tests bit 9 of d7, then branches if the last result was zero, then loads 38 into d1, then calls another routine, then jumps to another point in the code.
- `frag_btst_beq_moveq_bsr_bra_2`: Short code fragment that tests bit 10 of d7, then branches if the last result was zero, then loads 38 into d1, then calls another routine, then jumps to another point in the code.
- `frag_btst_beq_bne_moveq_bsr_bra`: Short code fragment that tests bit 16 of d7, then branches if the last result was zero, then tests bit 4 of the memory at an offset from a3, then branches if the last result was not zero, then loads 27 into d1, then calls another routine, then jumps to another point in the code.
- `frag_btst_beq_moveq_bsr_bra_3`: Short code fragment that tests bit 11 of d7, then branches if the last result was zero, then loads 22 into d1, then calls another routine, then jumps to another point in the code.
- `process_text_run_with_font_effects`: Iterates over a null-terminated text string pointed to by a0, writing processed character codes into a destination buffer at a1 while advancing a control-data pointer in a3.
- `frag_btst_beq_moveq_bsr_bra_4`: Short code fragment that tests bit 1 of d6, then branches if the last result was zero, then tests bit 1 of d7, then branches if the last result was zero, then loads 16 into d1, then calls another routine, then jumps to another point in the code.
- `frag_moveq_bsr_bra`: Short code fragment that loads 22 into d1, then calls another routine, then jumps to another point in the code.
- `compute_and_merge_sprite_cell`: Reads two bytes indexed by the current character code from tables at a6 and a2, computes a cell value by halving one byte, subtracting it from the other, scaling the result by a multiplier in d0 with a right-shift of 5, adding back the halved value, and optionally adding 3 when certain flag bits in d2 and d3 are set and a lookup at a4 confirms it.
- `compute_scaled_shifted_product`: Multiplies the low word of one register by a word input and returns a pair of values: the high half of the product and the low half after adding sixteen and shifting right five bits.
- `initialize_and_clear_buffers`: Stores the offsets of the speech tables and buffers into the device state structure, advances several of those pointers and clears a set of word fields.
- `frag_addq_bsr_beq_bvs_move_rts`: Short code fragment that adds 1 to the memory at an offset from a5, then calls another routine, then branches if the last result was zero, then branches if the overflow flag is set, then calls another routine (4 times in a row), then copies 0 to the condition codes, then returns.
- `processes_character_codes_into_frame`: Reads bytes from three input streams, looks up each code in a table of long-word entries, and either stores the low nibble as a frame value with an incrementing index or sets bit 7 on the previous frame byte when bit 26 of the entry is set.
- `test_character_flags_and_advance_pointers`: Tests the sign of a byte in d1 and branches away if non-negative, then tests bit 7 of a byte at offset negative one from a4 plus d4 and bit 5 of d1.
- `converts_character_codes_to_font_bitmap`: Multiplies each input character code by 199, shifts right by 7 to derive a glyph index, optionally adds 2 if bit 6 of the preceding source byte is set, then writes up to two bytes per glyph into an output buffer at a4 indexed by d4.
- `set_flag_and_store_indices`: Sets a flag bit in the frame byte before the current index, then stores the current index and, when no marker was recorded, a fallback index into two fields of the device state.
- `process_fragment_attribute_bytes`: Reads three parallel byte streams (from pointers at offsets 124, 132, and 128 of the a5 structure) in a loop until a terminator byte of 255 is found, setting attribute flags on a buffer pointed to by offset 104 based on each control byte: flag 4 ORs bits into the current position, other values are looked up in a table at a3 to test bit 15 for early exit.
- `index_table_and_test_control_flags`: Copies d0 into d3, shifts it left by two to form a word index, then loads a long from the table at a3 plus that index.
- `clamp_byte_to_signed_range`: Tests bit 4 of d2 and exits if clear.
- `frag_subq_move_moveq_bra`: Short code fragment that subtracts 1 from a0, then subtracts 1 from a1, then subtracts 1 from a2, then copies a0 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then copies a2 to the memory at an offset from a5, then loads 0 into d7, then copies d4 to d0, then jumps to another point in the code.
- `frag_or_move_cmpi_beq_bne_moveq_bra`: Short code fragment that merges d7 into an indexed entry from a4, then copies d0 to d2, then compares an indexed entry from a6 with 2, then branches if the last result was zero, then compares an indexed entry from a6 with 14, then branches if the last result was not zero, then loads 255 into d1, then copies 16 to d7, then merges d7 into an indexed entry from a4, then jumps to another point in the code.
- `frag_moveq_btst_bne_add_bmi_cmp_bge_clr`: Short code fragment that loads 1 into d1, then loads 0 into d7, then tests bit 5 of an indexed entry from a4, then branches if the last result was not zero, then adds d1 to d2, then branches if the last result was negative, then compares d4 with d2, then branches if the comparison was greater or equal, then clears an indexed entry from a6, then jumps to another point in the code.
- `swap_and_clear_byte_flags`: Copies a value between two positions in the table, clearing the source when the positions differ.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a5 to a1, then copies d4 to d0, then jumps to another point in the code.
- `frag_ori_dbra_rts`: Short code fragment that merges 1 into an indexed entry from a1, then loops back while counting down d0, then returns.
- `or_mask_into_buffer_with_early_exit`: Selects a mask byte of 0, 4, or 8 based on a control byte read from one byte before a pointer in the device structure, then ORs that mask into successive bytes of a buffer starting at index d4 minus 1 and walking downward.
- `set_tile_and_mask`: The routine updates a byte in a screen buffer using a mask derived from a map byte, and optionally masks and sets a flag in another byte based on a scan leftwards in a second buffer.
- `accumulate_table_entries`: Calls a sequence of unnamed routines depending on two state fields, then adds a stored word to each of eight consecutive long entries in the table at the state's table offset.
- `clamp_value_and_store_char_2`: Computes a value by adding 4 to d7, dividing by 3, then scaling by twice the difference of 6 minus d6 (clamped to zero), adding 123, and subtracting d6 times 8.
- `clamp_value_and_store_char`: Clamps a word value into a fixed lower and upper bound and stores the result as a byte at an offset from a table pointer.
- `compute_and_adjust_table_values`: Computes a base value by subtracting a threshold (110 or 115 depending on bits 2-3 of a preceding entry) from an input and dividing by a count, then applies a scaling correction when the count exceeds three.
- `adjust_table_values_loop`: Computes the absolute difference between two table entries, scales it and adds it to a destination byte.
- `compute_scaled_char_values_2`: Loops backwards over flagged entries, computing scaled values from two tables with multiplications and shifts and writing them to two destination buffers.
- `frag_addi_asr_add_moveq_move_ext_muls_b`: Short code fragment that adds 64 to d2, then shifts d2 right by 7, then adds d2 to an indexed entry from a3, then loads 0 into d2, then copies an indexed entry from a2 to d2, then sign-extends d2, then multiplies d2 by 65498 (signed), then branches if the last result was not negative, then subtracts 64 from d2, then jumps to another point in the code.
- `compute_scaled_char_values`: Loops backwards over the flagged entries, computing scaled values from two tables with multiplications and shifts and writing them to two destination tables.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to d1, then copies d1 to d0, then jumps to another point in the code.
- `adjust_adjacent_tile_heights`: Checks bit 5 of a mask entry indexed by d0; if clear, exits.
- `frag_addi_asr_add_moveq_move_ext_muls_b_2`: Short code fragment that adds 64 to d2, then shifts d2 right by 7, then adds d2 to an indexed entry from a3, then loads 0 into d2, then copies an indexed entry from a3 to d2, then sign-extends d2, then multiplies d2 by 65485 (signed), then branches if the last result was not negative, then subtracts 64 from d2, then jumps to another point in the code.
- `frag_addi_asr_add_moveq_move_subi_muls`: Short code fragment that adds 64 to d2, then shifts d2 right by 7, then adds d2 to an indexed entry from a3, then loads 0 into d2, then copies an indexed entry from a6 to d2, then subtracts 110 from d2, then multiplies d2 by 65510 (signed), then branches if the last result was not negative, then subtracts 64 from d2, then jumps to another point in the code.
- `frag_addi_asr_add_moveq_move_subi_muls_2`: Short code fragment that adds 64 to d2, then shifts d2 right by 7, then adds d2 to an indexed entry from a6, then loads 0 into d2, then copies an indexed entry from a6 to d2, then subtracts 110 from d2, then multiplies d2 by 26 (signed), then branches if the last result was not negative, then subtracts 64 from d2, then jumps to another point in the code.
- `adjust_height_with_mask`: Computes an index by adding 64 to d2 and shifting right by 7, then adds that value as a byte to the entry at (a6, d1).
- `frag_add_bra`: Short code fragment that adds d2 to an indexed entry from a2, then jumps to another point in the code.
- `compute_weighted_byte_adjustment`: Selects a multiplier (19, 32, or 38) based on a counter value in d2, then reads a signed byte from a table indexed by d0 via a3, multiplies it by the selected factor, and applies a rounding offset of plus or minus 64 depending on the sign of the product.
- `frag_addi_asr_add_moveq_move_ext_muls_b_3`: Short code fragment that adds 64 to d2, then shifts d2 right by 7, then adds d2 to an indexed entry from a3, then loads 0 into d2, then copies an indexed entry from a3 to d2, then sign-extends d2, then multiplies d2 by d7 (signed), then branches if the last result was not negative, then subtracts 64 from d2, then jumps to another point in the code.
- `adjust_tile_heights_with_mask_2_2`: Iterates over tile entries using a mask table in a4, adjusting height values stored at multiple pointer-indexed arrays (a2, a3, a6) by applying signed offsets derived from constants 110 and 64, with conditional branching based on mask bits and a counter value.
- `adjust_tile_heights_with_mask_3`: Iterates over tile entries using a mask table in a4, adjusting height values stored at multiple pointer-indexed arrays (a2, a3, a6) by applying scaled offsets derived from constants 110 and 75 with multipliers selected based on a stack parameter, then propagates adjustments between adjacent tiles when specific mask bits are set.
- `adjust_tile_heights_with_mask_2`: Iterates over tile entries using a mask table in a4, adjusting height values stored at multiple pointer-indexed arrays (a2, a3, a6) by applying constant offsets of 105 and 75 or scaling via multiplication by 102, then processes a second entry from offset 158 of the structure in a5 with similar mask-gated adjustments using constants 75 and 106.
- `frag_moveq_move_ext_muls_bpl_subi_bra`: Short code fragment that loads 0 into d1, then copies an indexed entry from a2 to d1, then sign-extends d1, then multiplies d1 by 102 (signed), then branches if the last result was not negative, then subtracts 64 from d1, then jumps to another point in the code.
- `frag_addi_asr_add_moveq_move_bra`: Short code fragment that adds 64 to d1, then shifts d1 right by 7, then adds d1 to an indexed entry from a3, then loads 0 into d7, then copies d0 to d2, then copies an indexed entry from a6 to d7, then jumps to another point in the code.
- `adjust_tile_heights_with_mask`: The routine iterates over a byte range using a mask in a global variable and a table pointed to by a register, updates a byte in a destination buffer from a source buffer with a scaled difference based on a running maximum, and writes an accumulated scaled value to another buffer.
- `frag_movea_nop_moveq_move_bra`: Short code fragment that copies the memory at an offset from a5 to a2, then copies the memory at an offset from a5 to a0, then pauses for one no-operation step, then loads 0 into d1, then copies d4 to d0, then jumps to another point in the code.
- `scale_buffer_by_signed_factor_2`: Walks a byte range backwards from the index in d0 down to -1, skipping entries whose high nibble in the buffer pointed to by a0 is zero.
- `scale_buffer_by_signed_factor`: Walks a byte range backwards, skipping entries whose high nibble is zero.
- `reconstruct_samples_from_deltas`: First loops over all samples using a count at offset 158 of the structure in a5, reconstructing absolute sample values from delta-encoded data by subtracting prediction and residual tables when bit 5 of a flags byte is set.
- `frag_addq_move_sub_dbra_bra`: Short code fragment that adds 1 to d0, then copies an indexed entry from a0 to an indexed entry from a1, then copies an indexed entry from a1 to an indexed entry from a0, then subtracts d6 from an indexed entry from a0, then copies an indexed entry from a0 to an indexed entry from a6, then adds 5 to an indexed entry from a6, then loops back while counting down d2, then jumps to another point in the code.
- `dispatch_by_command_type`: Checks d2 for values 1 or 2, branching to separate handlers; otherwise reads a byte from the source buffer in a0 at index d0, subtracts 69, sets d2 to 3, loads a fixed address into a4 and calls another routine, then reloads a4 from offset 108 of the structure in a5, decrements d2 by 3, and branches onward.
- `accumulate_bytes_and_write_results_3`: Loops over a range of bytes indexed by d0, copying each byte from the source buffer in a0 to the destination buffer in a1, subtracting a delta value, and writing the result to a third buffer in a6 with an offset adjustment.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then jumps to another point in the code.
- `frag_lea_bsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then jumps to another point in the code.
- `frag_movea_move_bra_3`: Short code fragment that copies the memory at an offset from a5 to a4, then copies 110 to d6, then copies d5 to d0, then jumps to another point in the code.
- `fill_buffer_and_smooth_segment`: Loops downward through a flag table indexed by d0, writing a default value into three output buffers while adding twice the lower nibble of each flag byte to one buffer.
- `scan_flag_table_and_compute_average`: Scans backward through a flag table indexed by d0 using a4 as the base pointer, branching when bit 5 of a byte is set or when the counter reaches -1.
- `accumulate_bytes_and_write_results_2`: Loops over a range of bytes indexed by d0, copying each byte from the source buffer in a1 to the destination buffer in a0, subtracting a delta held in d7, storing the result into an accumulator buffer in a6 with 5 added.
- `frag_moveq_move_bra_2`: Short code fragment that loads 0 into d7, then loads 0 into d1, then copies d4 to d0, then jumps to another point in the code.
- `accumulate_bytes_and_write_results`: Accumulates a running maximum over a range of bytes and derives a scaled value from it.
- `frag_movea_subq_moveq_move_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to a2, then subtracts 1 from a0, then subtracts 1 from a1, then subtracts 1 from a2, then loads 0 into d2, then copies d4 to d0, then jumps to another point in the code.
- `process_pixel_block_flags`: Iterates backward over pixel indices, checking bit 5 of each flag byte at a4 plus d0; for flagged pixels it reads a type byte from the buffer in a0, looks up a four-byte entry in a global table, and based on bits 1 and 9 of that entry selects a multiplier (26 or 102) and source plane pointer to compute a signed delta applied to pixel planes at offsets 92, 96, 100, 108 and 116 of the structure in a5.
- `frag_movea_moveq_move_subi_muls_bpl_bra`: Short code fragment that copies the memory at an offset from a5 to a6, then loads 0 into d1, then copies an indexed entry from a6 to d1, then subtracts 110 from d1, then multiplies d1 by 26 (signed), then branches if the last result was not negative, then subtracts 64 from d1, then jumps to another point in the code.
- `adjust_pixel_pair_values_2`: Adds a bias of 64 to an input value in d1, shifts it right by 7 to produce a signed delta, and adds that delta as a byte to three separate pixel buffers pointed to by offsets 92, 120, and 116 from a5 at index d0.
- `adjust_pixel_pair_values`: Iterates over pixel indices from d0 downward, computing a signed product of a byte value and a constant multiplier to derive an adjustment amount, then adds or subtracts that amount from paired byte buffers at offsets in the structure pointed to by a5.
- `frag_move_subq_cmp_beq_bra`: Short code fragment that copies d4 to d7, then subtracts 1 from d7, then compares d7 with d0, then branches if the last result was zero, then copies 64 to d7, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 86 to d7, then jumps to another point in the code.
- `frag_move_movea_moveq_ext_muls_bpl_subi`: Short code fragment that copies 26 to d7, then copies the memory at an offset from a5 to a3, then copies the memory at an offset from a5 to a6, then loads 0 into d2, then copies an indexed entry from a3 to d2, then sign-extends d2, then multiplies d2 by d7 (signed), then branches if the last result was not negative, then subtracts 64 from d2, then jumps to another point in the code.
- `apply_scaled_byte_deltas`: Calculates a signed value by adding 64 to a word in d2 and shifting it right by 7, then adds this value to a byte at offset d0 of a structure in a6 and subtracts it from a byte at offset d0 of a structure in a3, looping until d0 reaches zero.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `copy_adjust_bytes_feedback`: Copies bytes between buffers, updates a feedback value by multiplying it with a table entry and shifting, subtracts the feedback from each byte, and writes the adjusted bytes to two output areas.
- `execute_multiple_subroutines`: Clears all eight data registers, then performs a series of calls to other routines using pointers derived from an offset of 40 in a structure in a5 and an offset of 40 in a6, finally calling another routine if a byte at offset 219 of the structure in a5 is non-zero.
- `call_increment_index_routine`: Loads a pointer from an offset of 40 in a structure in a5, adds 3, 4, and 5 to that pointer respectively, and calls another routine after each addition.
- `interpolate_and_store_bytes`: Linearly interpolates between the first byte of a record and a byte selected by an index, storing each intermediate value at eight-byte intervals in the buffer.
- `frag_moveq_addq_move_cmpi_bne_rts`: Short code fragment that loads 0 into d1, then adds 8 to d1, then copies an indexed entry from a0 to d6, then compares d6 with 255, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_bne_addq_bra`: Short code fragment that compares d6 with 254, then branches if the last result was zero, then compares d1 with 8, then branches if the last result was not zero, then adds 8 to a0, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_moveq_addq_tst_beq_cmpi_bne_rts`: Short code fragment that loads 0 into d1, then adds 8 to d1, then tests an indexed entry from a0, then branches if the last result was zero, then compares an indexed entry from a0 with 255, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_addq_bra`: Short code fragment that compares d1 with 8, then branches if the last result was not zero, then adds 8 to a0, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decode_command_byte_stream`: Reads control bytes sequentially from a buffer at offset 232 of the structure in a5, stopping when a byte equals 255.
- `process_character_command_bytes`: Reads control bytes from a command stream pointed to by a3, masks each with 63, and looks up a corresponding entry in a table indexed by a counter at a2.
- `frag_lsl_adda_bra`: Short code fragment that shifts d0 left by 3, then adds d0 to a0, then jumps to another point in the code.
- `frag_lsr_cmpi_bne_move_bra`: Short code fragment that shifts d3 right by 2, then compares d3 with 42, then branches if the last result was not zero, then copies 96 to d3, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares d3 with 43, then branches if the last result was not zero, then copies 97 to d3, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares d3 with 44, then branches if the last result was not zero, then copies 98 to d3, then jumps to another point in the code.
- `copy_bytes_with_stride`: Copies five bytes spaced 99 bytes apart from a source table (base in a1 plus offset 99) into the buffer at a0, repeating this block d0 times with an outer loop.
- `initialize_device_state`: Sets up pointers into the device structure at offsets 232, 1256, and 744 from a5, loads a global address into a4 and a pointer from offset 40 of the structure into a6.
- `frag_bset_moveq_move_cmp_bne_rts`: Short code fragment that sets bit 31 of d4, then loads 0 into d0, then loads 0 into d2, then copies the memory at a0 (advancing a0) to d0, then compares d0 with d5, then branches if the last result was not zero, then returns.
- `process_sprite_attribute_bytes_2`: Reads attribute bytes from a data stream via a1 and processes each based on a command type in d0: for type 1 or 2 it copies an 8-byte sprite record backward from a6 to fill repeated entries, otherwise it looks up the byte in a table at a4, applies masking and OR operations to set priority and control bits across two interleaved 8-byte sprite slots, and advances the output pointer a6 by the computed offset.
- `process_sprite_attribute_bytes`: Loops over attribute bytes read from a data stream pointed to by a0, looking up each byte in a table at a4 (indexed by word-scaled offset) and checking specific flag bits.
- `frag_lsl_adda_bra_2`: Short code fragment that shifts d2 left by 3, then adds d2 to a6, then jumps to another point in the code.
- `walk_byte_command_stream`: Walks a byte-coded stream starting at offset 3 of the buffer pointed to by a global variable, reading one byte per iteration.
- `frag_move_addq_bra`: Short code fragment that copies an indexed entry from a1 to the memory at a0 (advancing a0), then copies the memory at a0 to d0, then copies an indexed entry from a1 to the memory at a0 (advancing a0), then copies the memory at a0 to d0, then copies an indexed entry from a1 to the memory at a0, then adds 6 to a0, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `check_first_entry_marker_byte`: Sets d6 to 255, computes an index as 6 shifted left by 3 (48 decimal), reads one byte from that offset of the structure in a6 into d3, and compares it against 255.
- `frag_add_dbra_move_lsr_addq_bra`: Short code fragment that adds d3 to d0, then loops back while counting down d1, then copies the memory at an offset from a6 to d3, then adds d3 to d0, then shifts d0 right by 3, then copies d0 to the memory at an offset from a6, then adds 8 to a6, then jumps to another point in the code.
- `check_sentinel_byte_value`: Computes an index by multiplying 6 by 8 into d2, reads the byte at offset d2 from the table pointed to by a6, and compares it against 255 in d6.
- `accumulate_weighted_byte_values`: Loops over a table of 8-byte records pointed to by a6, accumulating doubled byte values from the table into d0 across iterations controlled by a counter in d1.
- `initialize_command_stream_pointers`: Loads four pointers from offsets e8, 4e8, 2f08, and 28 of the structure in a5 into registers a0, a2, a4, and a6 respectively, zeroes d0 and d2, then reads the first byte from the buffer in a0.
- `process_command_byte_stream`: Reads command bytes from a stream pointed to by a2, masks each with 63, and dispatches based on the opcode in d0: opcodes 66 and 69 add the value to byte offsets of 8-byte entries at a6; opcode 47 writes -26 into those entries; other opcodes index a table at a4 (scaled by 4) and check bits 11, 16, and 12 to either write a computed value or skip forward.
- `frag_moveq_subq_add_addq_dbra_bra`: Short code fragment that loads 10 into d3, then subtracts 1 from d2, then adds d3 to the memory at an offset from a6, then adds 8 to a6, then loops back while counting down d2, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 250 into d3, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 250 into d3, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 250 into d3, then jumps to another point in the code.
- `frag_move_subq_addq_dbra_bra`: Short code fragment that copies 230 to d3, then subtracts 1 from d2, then copies d3 to the memory at an offset from a6, then adds 8 to a6, then loops back while counting down d2, then jumps to another point in the code.
- `frag_subq_move_subi_asr_add_addq_dbra_b`: Short code fragment that subtracts 1 from d2, then copies the memory at a6 to d3, then subtracts 43 from d3, then shifts d3 right by 2, then adds d3 to the memory at an offset from a6, then adds 8 to a6, then loops back while counting down d2, then jumps to another point in the code.
- `decode_nibble_checksum_bytes`: Processes a byte array in two passes.
- `allocate_signals_and_wait_loop`: Allocates an exec message port with AllocSignal, stores the current task via FindTask into offset 49 of the structure in a3, allocates two signals with AllocSignal, combines their bits into a mask stored at offset 776, then enters a loop that calls another routine to poll for messages and blocks on exec.Wait using the signal mask until one is received.
- `poll_device_for_messages`: Loops checking bit 6 of a status byte at offset 34 of the structure in a2, setting bit 0 and calling a library function to retrieve a message.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of the memory at an offset from a2, then clears bit 0 of the memory at an offset from a2, then returns.
- `initialize_speech_device_io`: Populates eight pointers spaced 480 bytes apart into the device structure, computes an audio period by dividing a constant by a frequency field, then sends an AUDIO voice allocation command via DoIO.
- `initialize_audio_channel_state`: Clears twelve words at the start of the channel structure in a5, computes a period value from fields at offsets 216 and 30, then reads command bytes from the stream pointer in a6 into various channel fields.
- `render_audio_samples_dual_buffer`: Renders audio samples into one of two 256-byte DMA buffers by decoding four nibbles per sample through a lookup table in a0 indexed via a page table in a1, summing the results and writing the byte twice for stereo output.
- `process_audio_channel_command`: Reads command bytes from the stream in a6, storing volume at offset 1, frequency high at offset 3, and control flags at offsets 5 and 14 of the structure in a5.
- `process_audio_channel_command_2`: Reads a command byte from the stream in a6, stores it at offset 12 of the channel structure in a5, and computes a pointer into a sub-table at offset 162 based on nibbles of the command.
- `render_audio_samples_to_buffer`: Renders audio samples by reading nibbles from a data table indexed via a lookup table pointed to by a4, combining them with values from another table in a1, and writing the resulting bytes sequentially into an output buffer at a3.
- `update_audio_channel_period`: Adds the signed period increment at offset 18 of the channel structure in a5 to d5, negates the increment when the accumulated value reaches zero or 479, and stores the result as the new period at offset 16.
- `frag_subq_bpl_move_bra`: Short code fragment that subtracts 1 from d0, then branches if the last result was not negative, then copies d5 to the memory at an offset from a5, then jumps to another point in the code.
- `wait_for_audio_dma_requests`: Computes an I/O request address from a chain of structures, reads a channel count at offset 68, multiplies it by 68 to get a byte offset, then loops that many times calling the WaitIO library function on successive request blocks.
- `enable_dma_if_flag_set`: Checks a flag bit in the device state and, when it is set, writes the DMA control register to enable the audio channels.
- `process_audio_volume_interrupt`: Enables interrupts by writing 16384 to INTENA, increments a counter at offset 294 of the device structure, reads a byte from a2 and compares it with a stored value at offset 70.
- `frag_subq_bge_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the comparison was greater or equal, then copies 49152 to a fixed memory address, then returns.
- `frag_moveq_move_mulu_tst_bne_movea_adda`: Short code fragment that loads 0 into d2, then copies the memory at an offset from a3 to d2, then copies d2 to d7, then multiplies d7 by 68 (unsigned), then tests the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a4 to a1, then copies a1 to a2, then adds d7 to a2, then jumps to another point in the code.
- `start_audio_channels_then_reenable_dma`: Loops over consecutive 68-byte channel structures starting from a table pointer in a global variable, setting bit 0 of the status byte at offset 30 and calling a library function through offset 20 of each structure.
- `disable_dma_and_check_audio`: Disables DMA by writing to the DMACON register at CIA-A base, then loops over audio channel structures pointed to by a2, calling a library function via offset -474 in a6 for each channel.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at an offset from a3, then jumps to another point in the code.

### Bermuda Project (1987)(MirrorSoft)[cr CCS].adf:BermudaProject

- `disable_interrupts_copy_stub_jump`: Calls another routine, then calls exec.SuperState via the Exec library base.
- `decompress_bitstream_to_chip_buffer`: Copies a block of four-byte words from chip memory to a work buffer, then decodes a bit-compressed stream into a second chip-memory region by reading run-length codes via helper routines and expanding bits with shift-and-rotate loops.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_right_bits_with_early_exit`: The routine shifts a 32-bit value right by one bit repeatedly, loading a new 32-bit word from a table pointed to by a pointer each time the shifted value becomes zero, and stops early if a counter reaches -1.
- `open_dos_and_wait_disk_button`: Opens dos.library using a filename string, retrieves the standard input handle via library offset -60, then loads a disk-side change handler at offset -48 with a callback address and size 775 bytes.

### Bermuda Project (1987)(MirrorSoft)[cr CCS].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_bitmapped_tiles_to_planes`: Decodes four-byte tile descriptors through a two-level lookup table indexed by a base pointer, producing 16-bit pixel masks that are OR-blended into four bitplane buffers spaced 4000 bytes apart, repeating for a row count in d6 while decrementing a global frame counter and advancing the source descriptor pointer by a fixed stride.
- `blit_bitmapped_tiles_to_planes_2`: Decodes four-byte tile descriptors through a two-level lookup table indexed by a base pointer, producing 16-bit pixel masks that are OR-blended into four bitplane display buffers spaced 32768 bytes apart.
- `frag_clr_tst_beq_st_bra`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `blit_masked_bitonal_rect`: Reads four 16-bit parameters from the structure pointed to by a0 (source x, source y, width, height), clamps them to a 200-by-320 region, and computes left/right bitmasks from a lookup table of 16-bit patterns.
- `fill_copper_instruction_buffer`: Writes a sequence of Amiga coprocessor instruction pairs into a fixed memory area starting at an absolute address, using nested loops to fill repeated blocks of color-register load and wait instructions with specific constant values.
- `frag_bsr_bra_3`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `clamp_coordinates_and_pack`: Reads two words from chip RAM offsets 870 and 872 into d0 and d1, adds 10 to each, then clamps d1 to a maximum of 200 and d0 to a maximum of 102.
- `clamp_coordinates_and_fill_copper_list`: Reads two words from chip RAM offsets 870 and 872, clamps the first to a maximum of 102 and the second to a maximum of 180.
- `frag_movem_lea_move_clr_subq_bsr_dbra_r`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies the memory at a6 to d7, then clears the memory at a6 (advancing a6), then subtracts 1 from d7, then copies the memory at a6 (advancing a6) to d2, then calls another routine, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_moveq_move_lsr_rts`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then shifts d0 right by 1, then returns.
- `initialize_display_and_load_graphics`: Looks up a descriptor from a table indexed by d0, calls a coprocessor display initialization routine, then calls two sub-routines with d0 and d1 set to zero for buffer setup.
- `reset_state_and_parse_tokens`: Saves all data and address registers to the stack, calls another routine for opcode dispatch processing, then clears three bytes at chip RAM offsets 1488, 1487, and 1489.
- `frag_movem_addq_bra`: Short code fragment that saves registers on the stack, then adds 7 to a fixed memory address, then jumps to another point in the code.
- `process_opcode_dispatch_loop`: Reads bytes from a linked data structure, accumulates 8 bits into a word by shifting and adding pointer offsets, then dispatches on the resulting opcode value to set global flags, modify a saved offset via division, or look up values from two tables indexed by a command code.
- `frag_movem_lea_move_addq_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at a0 to d1, then copies d0 to an indexed entry from a0, then adds 1 to the memory at a0, then restores saved registers from the stack, then returns.
- `traverse_linked_data_nodes`: Walks a chain of records starting from a global table, reading byte flags and 16-bit offsets to follow links; when bit 7 of a byte is clear it uses the word at offset 2 of a secondary table as the next pointer, otherwise the word at offset 0, and calls another routine for each negative-offset node until a zero terminator is found.
- `fill_sprite_color_table`: Writes two longwords of value 84 (a color index) to each entry of a global table starting at offset four bytes into the table, repeating for 590 entries, effectively filling the sprite color palette with that single color.
- `parse_token_string_from_buffer`: Iterates through a null-terminated string in chip RAM starting at a global pointer, scanning for space and period delimiters to extract tokens.
- `decode_packed_nibble_run_lengths`: Calls another routine to get a word index, looks up a pointer from a global table and reads a byte from it, splitting the byte into a low nibble and a high nibble.
- `blend_pixel_bytes_into_bitmaps`: Shifts a 16-bit value in d0 left by 8 then right by the count in d1, and ORs the resulting high byte into three consecutive bytes at offsets 0 through 2 of a bitmap pointed to by a4 plus an index in d2, then ORs the low byte into three consecutive bytes at the same offsets of a second bitmap pointed to by a3.
- `compute_linear_memory_offset`: Reads a byte from a global variable at chip RAM offset 1487, multiplies it by 6, extracts the remainder modulo 8 and subtracts it, divides by 8, multiplies the quotient by 150, adds 1, then reads another byte at offset 1488, sign-extends it, shifts left by 2, and adds that to the result in d2.
- `clear_paired_three_byte_buffers`: Calls another routine, then loops six times using a byte offset in d2, clearing three consecutive bytes at each of two parallel buffer locations (one based on a fixed address and the other 336 bytes later) by writing zero to offsets 0, 1 and 2 from d2.
- `apply_xor_mask_to_display_rows`: Reads four 16-bit values from a structure pointed to by a0, computes a destination pointer into chip RAM at offset 16000 from a global base, then loops over rows XORing each word with a mask value looked up from a jump table based on the low nibbles of two input coordinates, advancing by 40 bytes per row.
- `initialize_coprocessor_display_registers`: Sets BPLCON0 to 16896, clears BPL1MOD and BPL2MOD, sets DDFSTRT to 56 and DDFSTOP to 208, looks up a descriptor from a table indexed by d0, stores two words from that descriptor into a global variable, then writes DIWSTRT, DIWSTOP, DMACON with bit 15 set, and loads COP1LCH with the descriptor address.
- `store_display_parameters_to_globals`: Scales d0 by 4 to index a table and stores the resulting longword into a global variable at chip RAM offset 846, copies two longwords from the structure in a0 into globals at offsets 786 and 790, and computes a width value by subtracting the word at offset 2 from the word at offset 6 of the structure then shifting right by 3, storing it at offset 782.
- `store_table_entry_to_global`: Scales d0 by 4 to index a PC-relative table and stores the resulting longword into a global variable at chip RAM offset 866, after saving and restoring d0 and d1 on the stack.
- `fill_coprocessor_move_block`: Selects a destination pointer either from a global variable or from a table indexed by d0, reads four bytes from a descriptor pointed to by a PC-relative table indexed by d1, sign-extends and packs them into two 32-bit values, then writes those two values alternately eight times per iteration in a loop of 1000 iterations, advancing the destination pointer by 8 longwords each pass.
- `frag_movem_asl_lea_move_rts`: Short code fragment that saves registers on the stack, then shifts d0 left by 1, then loads the address of a fixed memory address into a0, then copies d1 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `decompress_four_interleaved_bitmaps`: Loads a pointer from a jump table indexed by d0, then sets up four destination buffers spaced 8000 bytes apart.
- `decompress_byte_stream`: Decompresses a run-length encoded byte stream from the source buffer in a0 to the destination buffer in a6, writing at most d1 bytes.
- `initialize_level_data_and_load_resources`: Decrements d0 by 1, multiplies by 16 to compute an index, then calls several setup routines.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 255 into d0, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movem_movea_asl_lea_moveq_move_bsr`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then shifts d0 left by 5, then loads the address of an indexed entry from a0 into a0, then loads 15 into d0, then copies the memory just below a0 (moving a0 down) to d1, then calls another routine, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `clear_structure_word_fields`: Computes the address of a 32-byte structure indexed by d0 from a global base pointer, then loops over 16 words within that structure, calling another routine for each nonzero word.
- `encode_sectors_with_dma_buffer`: Decrements d0 by one, multiplies by 16 to compute a byte count stored in d7, then calls two sub-routines for setup.
- `frag_move_bra_6`: Short code fragment that copies 116 to a fixed memory address, then copies 117 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bsr_subq_bcs_dbra_rts`: Short code fragment that copies d7 to the stack, then calls another routine, then subtracts 1 from d7, then branches if the carry flag is set, then calls another routine, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `encode_disk_sector_data`: Encodes ten sectors of input data from a0 into a DMA buffer at a fixed address by splitting each longword into even and odd bit planes, appending zero-padded blocks and an XOR checksum, then programs the floppy controller (disk path pointer, DMA enables, track timing) and waits for the CIAB interrupt to initiate the write.
- `apply_bit_permutation_transform`: Applies a bitwise permutation to a sequence of longwords pointed to by a2, using the mask a fixed address and a carry chain seeded from the byte just before the data.
- `frag_subq_bne_moveq_movem_rts`: Short code fragment that subtracts 1 from d6, then branches if the last result was not zero, then loads 255 into d0, then restores saved registers from the stack, then returns.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `load_disk_track_data`: Configures Amiga custom chip DMA and disk registers (DSKPTH, DMACON, DSKSYNC, ADKCON, DSKLEN) to read raw disk sectors into a buffer at address 685CC. Waits for the disk-ready flag in CIAB, retries up to an address times on timeout, then validates two magic longwords before deinterleaving 10 blocks of 128 longwords each by splitting and recombining bit fields.
- `frag_move_nop_bra`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then jumps to another point in the code.
- `frag_move_nop_bsr`: Short code fragment that copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 245 to a fixed memory address, then calls another routine.
- `frag_move_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 4000 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 118 to a fixed memory address, then copies 119 to a fixed memory address, then jumps to another point in the code.
- `frag_move_clr_rts`: Short code fragment that copies 127 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies 152 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies a fixed memory address to d0, then returns.
- `frag_move`: Short code fragment that copies 8 to a fixed memory address, then copies d0 to the stack, then copies a fixed memory address to d0, then copies the top of the stack to d0.
- `frag_rte_move_moveq_bsr`: Short code fragment that returns from the exception, then copies d0 to the stack, then loads 0 into d0, then calls another routine, then copies the top of the stack to d0, then returns from the exception.
- `cycle_palette_color_registers`: Clears bit 5 of the custom INTREQ register, then uses a global countdown variable as a state machine: when the counter reaches zero it decrements it and either rotates four saved color values through hardware color registers six through nine in forward or reverse order (selecting direction based on whether the counter was four or another value), or calls an external routine.
- `read_mouse_input_state`: Reads JOY0DAT to obtain relative X and Y mouse deltas, applies them to two global position variables with clamping (X max 319, Y max 198), stores the raw register value back, then checks POTGOR bit 10 and CIAA_PRA bit 6 to set two global button-state flags.
- `frag_move_clr_rts_2`: Short code fragment that copies 3840 to a fixed memory address, then copies 128 to a fixed memory address (2 times in a row), then copies a fixed memory address to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `check_input_button_states`: Loads two global position values into d0 and d1, then tests two global flag bytes to determine which interrupt mask bits to modify in the status register.
- `frag_lea_move_nop`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 9984 to the status register.
- `initialize_hardware_and_deinterleave`: Enables DMA and interrupts by writing to DMACON and INTENA, stores handler addresses into global variables, then calls display initialization.
- `clear_sprite_visibility_flags`: Iterates over a 36-by-25 grid of entries indexed from a global table pointer, computing each entry address via a longword offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_flag_and_set_global`: Tests a global long word at offset 1256; if nonzero it returns immediately.
- `advance_table_index_or_set_handler`: Reads a word from a global pointer and compares it to 48; if not equal it advances the pointer by 6, sets bits in a status byte and an entry's flag byte at chip RAM offset 1568, calls another routine with d0 as 316, increments a word at offset 12 of the result, sets bit 0 of offset 5, and stores 750 into a global variable.
- `allocate_entries_and_clear_globals`: Calls another routine with d0 set to 14 to allocate or retrieve a structure, then writes the value 558 to offset 12 and 3 to offset 11 of the returned pointer.
- `search_linked_list_by_index`: Loads a count from a global table, then walks a linked list of nodes via pointer chains.
- `frag_dbra_moveq_rts`: Short code fragment that loops back while counting down d3, then loads 0 into d0, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d1 to the memory at an offset from a0, then returns.
- `frag_movea_add_adda_rts`: Short code fragment that copies a fixed memory address to a0, then adds d0 to d0, then adds an indexed entry from a0 to a0, then returns.
- `frag_movem_moveq_move_asl_lea_movea_and`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies a fixed memory address to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then copies a0 to d0, then masks d0 with an address, then jumps to another point in the code.
- `search_table_entry_by_key`: Searches a variable-length table pointed to by a global pointer for an entry whose 24-bit key at offset 2 matches d0.
- `search_linked_list_for_match`: Sets bit 1 of the byte at offset 4 in a0, calls another routine to check a condition, then iterates through a linked list starting from a global structure pointer.
- `copy_and_dispatch_message`: Calls another routine with a0 as argument, then uses a global table indexed by the low 9 bits of a word at offset 4 of the structure in a0 to locate a target entry.
- `frag_cmpi_bcs_bcc_moveq_rts`: Short code fragment that compares a fixed memory address with 277, then branches if the carry flag is set, then compares a fixed memory address with 313, then branches if the carry flag is clear, then compares a fixed memory address with 277, then branches if the carry flag is set, then compares a fixed memory address with 311, then branches if the carry flag is set, then loads 255 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_cmpi_bcs_bcc_moveq_rts_2`: Short code fragment that compares a fixed memory address with 313, then branches if the carry flag is set, then compares a fixed memory address with 317, then branches if the carry flag is clear, then loads 255 into d0, then returns.
- `increment_decimal_counter_with_carry`: Increments a global byte at offset 5d9, then adds the value in d0 to a second global byte at offset 5ab and compares the result against 9.
- `validate_and_process_chip_address`: Saves registers, masks a1 to 24 bits for chip RAM addressing, calls another routine to validate the address, then tests bit 6 of the byte at offset 4 in the structure.
- `accumulate_scaled_byte_difference`: Saves d0 on the stack, shifts d0 right by 5 bits, extracts bits 5-7 from a byte at offset 5 of the structure pointed to by a0 and shifts that right by 5 as well.
- `frag_sub_move_andi_or_rts`: Short code fragment that subtracts d0 from d1, then copies a fixed memory address to d0, then subtracts d1 from d0, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then copies the memory at an offset from a0 to d1, then masks d1 with 31, then merges d0 into d1, then copies d1 to the memory at an offset from a0, then returns.
- `frag_lea_tst_bmi_cmp_beq_adda_bra`: Short code fragment that loads the address of a fixed memory address into a1, then tests the memory at a1, then branches if the last result was negative, then compares d2 with the memory at an offset from a1, then branches if the last result was zero, then adds 20 to a1, then jumps to another point in the code.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_tst_beq_movem_rts`: Short code fragment that copies a fixed memory address to a6, then calls the routine whose address is in a1, then tests d0, then branches if the last result was zero, then copies d0 to a6, then calls another routine, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_via_pointer_table`: Reads a word from the stack into d0, loads a long from the pointer in a4 into d0, and if nonzero loads two more longs from a4 into a1 and a2.
- `frag_move_movem_rte`: Short code fragment that copies 112 to a fixed memory address, then restores saved registers from the stack (2 times in a row), then returns from the exception.
