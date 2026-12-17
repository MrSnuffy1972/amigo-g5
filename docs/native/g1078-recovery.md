# Game 1078 (ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01078). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1807204 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 107 of 107 named (0 author symbols), 107 of 107 described (32 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 701 of 701 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 7 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1801 of 1801 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 14620 |
| code | 9434 |
| data | 1782465 |
| padding | 173 |
| unused | 512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf:bootblock | 1 | 40 | 2 |
| logged disk load from Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf boot-block load | 1 | 215 | 12 |
| logged disk load from Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf boot-block load | 1 | 107 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 665 | 44 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 531 | 34 |
| Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf bytes 35328-36352 (code never loaded by a reference run) | 1 | 243 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf: custom-format (non-DOS) disk, 1754 non-empty blocks: matched against track-loaded segments
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 2 of 2)/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf: the boot block reads 10240 bytes from disk offset 890880 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 306 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 395 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf: bytes 35328-36352 look like code no run loaded: recovered position-independently (load address unknown)
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf: 3 logged loads cover 16896 bytes of the image
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf: 7 track-loaded blocks found in recovered runtime segments and classified through them
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf:blocks 173-1739 (bytes 88576-890880)+92672#unpacked: high-entropy data file (7.83 bits/byte), classified as packed data
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf:blocks 173-1739 (bytes 88576-890880)+414208#unpacked: high-entropy data file (7.82 bits/byte), classified as packed data
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 1 of 2)[t +17 atx]/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf: blocks 173-1739 (bytes 88576-890880) hold 3 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 93% of the bytes
- ruff 'n' tumble (1994)(renegade)[cr pdx](disk 2 of 2)/Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.007, entropy 7.19)
- RAMSCAN: 6 confirmed routine segment(s) from the run-end RAM image, 84 bytes, added as run-time units
- 3 packed track region(s), 76800 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf:bootblock

- `alloc_load_and_jump`: Boot-block entry that allocates a buffer, reads blocks into it with exec I/O requests until the read flag clears, stores a fixed value in the loaded code and jumps there; returns minus one if the allocation fails.
- `load_two_blocks_and_call`: Issues two exec disk reads into fixed memory areas, calls one unnamed routine between them, and then calls the code at the second destination.

### logged disk load from Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf boot-block load

- `copy_block_with_alignment_fixups`: Copies a block of data between buffers, adjusting the source and destination pointers to even addresses before copying runs of longwords.
- `unpack_literal_and_repeat_runs`: Unpacks a compressed stream by alternating literal byte runs with repeated copies of earlier output, using counts from the bit reader, then copies ten words onto the stack and jumps through the address left there.
- `unpack_literal_and_repeat_runs_2`: Variant of the neighbouring unpacker: copies a literal run, then repeats copies of earlier output for a counted number of blocks, and when the block counter ends copies ten words onto the stack and jumps.
- `extract_flag_bit_from_table`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `tiny_moveq_moveq`: Small routine of 2 instructions that loads 255 into d0, then loads 16 into d1.
- `mask_and_conditional_call`: Masks one word with another, and when one byte is less than another it calls another routine and returns that routine's word instead of the masked value.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `accumulate_32bit_from_bytes`: Reads four consecutive bytes from a pointer and concatenates them into a single 32-bit value returned in a data register.
- `decode_and_fill_table`: Reads a count and that many bytes, then for each code length writes a bit mask and a derived value into table entries whose bytes match, building a lookup table for the bit reader.
- `copy_words_stack_and_jump`: Copies ten words from a global area onto the stack and jumps through the address left there.
- `restore_registers_from_stack`: Moves the value in d1 to a location on the stack, restores d0-d7 and a0-a7 from the stack, and returns.
- `clear_bytes_dbra_restore_regs_return`: Clears d0 plus one bytes starting at a6, stores a5 above the return address, restores all registers from the stack, releases the frame and returns.

### logged disk load from Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf boot-block load

- `refill_bit_reader_word`: Takes the longword just before the source pointer, stores its low byte together with a saved high byte as an output word, and returns the longword shifted right by one with its top bit set.
- `skip_bits_with_refill`: Shifts a bit buffer right by a requested count, calling the refill routine whenever the buffer runs out and reloading its counter from the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_clr_rts`: Short code fragment that copies the memory at a4 (advancing a4) to the memory just below a6 (moving a6 down), then clears a fixed memory address, then returns.
- `increment_and_reset_variable`: Increments a global variable if it is non-zero, then resets that variable to zero after processing.
- `update_global_variable`: Reads two word values from global memory locations, performs arithmetic operations on them, and updates a global variable based on comparison results.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_move_andi_lea_movea_rts`: Short code fragment that jumps to another point in the code, then copies a0 to the stack, then masks d0 with 3, then loads the address of a location in the code into a0, then copies d1 to an indexed entry from a0, then copies the top of the stack to a0, then returns.
- `traverse_null_terminated_string`: Inverts a boolean flag and then iterates through a sequence of memory locations, calling another routine if a non-zero byte is encountered.
- `initialize_dma_structure`: Initializes a data structure by traversing a linked list and setting up several memory locations with specific values.
- `frag_movea_moveq_move_dbra_rts`: Short code fragment that copies a0 to a1, then loads 0 into d0, then loads 87 into d1, then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `configure_dma_channels`: Configures DMA channels by incrementing a counter, clearing specific memory locations, and setting DMA control register values.
- `reset_audio_registers`: Resets audio volume registers to zero and configures DMA channels by writing specific values to custom hardware registers.
- `update_global_flags`: Updates multiple global bytes using the lower four bits of an input value, setting or clearing specific flags based on bit tests.
- `traverse_linked_list`: Traverses a linked list by checking null pointers at specific offsets and recursively calling another routine for each non-null entry.
- `update_object_properties`: If d1 is non-zero, it increments a global counter, calculates an offset using d0, reads a byte from a table to update a pointer and several values in a structure, and sets specific bytes at offsets 86, 87, 89, and 91.
- `update_bitfield_and_structure`: Checks a bit in a global variable to trigger a bitwise update to another global variable and performs a series of memory writes to a calculated offset.
- `clear_flags_and_call`: Clears two flags in a structure and conditionally calls multiple routines based on global state and structure fields.
- `process_flag_and_pointer`: Reads a byte at offset 57 from a structure, clears its lowest bit, and if the bit was set, updates a pointer and copies data from offsets 22 and 12 within the structure.
- `frag_bclr_beq_st_move_or_rts`: Short code fragment that clears bit 0 of the memory at an offset from a0, then branches if the last result was zero, then sets the memory at an offset from a0 to all ones, then copies 33280 to d0, then merges the memory at an offset from a0 into d0, then copies d0 to the memory at an offset from a6, then returns.
- `execute_bytecode_opcode`: Interprets a single instruction from an encoded data stream by reading an opcode and performing corresponding actions.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `copy_encoded_bytes`: Copies bytes from a source buffer to specific memory locations in a loop, with conditional branches that may skip certain copy operations.
- `frag_move_addq_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds 1 to a1, then jumps to another point in the code.
- `initialize_object_data`: Initializes object data by copying bytes from a source buffer to specific offsets in a structure, then processes conditional logic based on read values to update pointers and control flow.
- `frag_movea_bsr_rts`: Short code fragment that copies the memory at a0 to a2, then calls another routine (3 times in a row), then returns.
- `calculate_scaled_value_2`: Calculates a new value using multiplications and shifts, stores it in a structure, and clamps the result between 0 and 64, then stores the result in another structure and returns.
- `increment_index_and_scale`: Updates a value in a structure using a multiplier from a pointer and increments an index or resets it using a value from a table, then returns.
- `calculate_and_store_value`: Performs arithmetic calculations involving multiplication, division, and subtraction on byte values from a structure.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `set_word_constant`: Stores the constant value 64 into a word at offset 50 of a structure.
- `reset_structure_bytes`: If a pointer at offset 16 of a structure is non-zero, it sets offset 62 to 0, sets offset 63 to the negation of offset 63, copies a byte from offset 5 of the pointed-to memory to offsets 61 and 60, and sets offset 58 to 255.
- `update_index_and_value_2`: If a pointer in a structure is not null, it calculates a new value using a byte from a table and a short from the structure, stores it, and increments an index, potentially resetting it to a value from a table.
- `setup_sprite_properties`: Updates multiple fields in a structure including pointers, bytes, and short values based on data from a table.
- `load_table_data`: Updates a byte field in a structure if it differs from an input value, then copies multiple fields from a table into the structure.
- `clear_flag_and_update_pointer`: Clears the least significant bit of a flag byte in a structure and updates a pointer field if the bit was previously set.
- `frag_bclr_beq_st_move`: Short code fragment that clears bit 0 of the memory at an offset from a0, then branches if the last result was zero, then sets the memory at an offset from a0 to all ones, then copies 33280 to d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_sprite_tables`: Initializes sprite table pointers by loading a fixed address into a global variable, calling two subroutines, and then setting multiple hardware registers to the same value while clearing several memory locations.
- `frag_lea_move_dbra_movea_jsr_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 31 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then copies a fixed memory address to a1, then calls another routine, then copies a fixed memory address to d0, then calls another routine, then returns.
- `parse_and_copy_data`: Iterates through a null-terminated list of pointers to parse encoded strings and copy structured word data into a global structure.
- `frag_lea_movea_move_jsr_addq_andi_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to a1, then copies a1 to a fixed memory address, then calls another routine, then copies a1 to d0, then adds 1 to d0, then masks d0 with an address, then copies d0 to a fixed memory address, then returns.
- `parse_encoded_string`: Iterates through a byte stream, interpreting encoded characters and performing different operations based on character values, including calling subroutines and storing results in global variables.
- `iterate_string`: Reads bytes from a buffer until it encounters a zero byte or a negative value, incrementing a counter for each byte read.
- `setup_dma_transfer`: Configures multiple DMA control parameters using values from a table and waits for a status bit to change before updating the parameters and waiting again, repeating this process five times.
- `frag_move_swap_lsl_bra`: Short code fragment that copies 1 to d2, then swaps the halves of d7, then shifts d7 left by 8, then jumps to another point in the code.
- `frag_move_swap_bra`: Short code fragment that copies 3 to d2, then swaps the halves of d7, then jumps to another point in the code.
- `process_hex_digit_lookup`: Performs a lookup operation using bits from a register to index into a table, processes the result through a subroutine, and repeats this process a specific number of times.
- `populate_table_with_calls`: Repeatedly calls another routine to fill a table with returned words and modifies a global variable.
- `populate_table_with_calls_2`: Executes a loop that calls another routine multiple times to store results in a table and sets a global variable.
- `populate_table_and_dma`: Sets a global variable, enables DMA channels, and executes a loop that calls another routine to populate a table.
- `clear_dma_and_loop`: Clears a global variable, enables a DMA channel, and performs a loop of twenty iterations that calls another routine and conditionally calls a second routine based on a counter's least significant bit.
- `frag_jsr_move_bsr_dbra_rts`: Short code fragment that calls another routine, then copies 33024 to a fixed memory address, then copies 16 to d6, then calls another routine (3 times in a row), then loops back while counting down d6, then returns.
- `initialize_table_and_dma`: Initializes a table by calling routines multiple times and sets a global variable to enable DMA channels.
- `frag_movea_lea_move_bsr_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of the memory at an offset from a0 into a0, then copies 31 to d7, then copies the memory at a0 to d0, then calls another routine, then copies d0 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `fill_table_with_words`: Calls another routine multiple times in a loop, storing each returned word value into a specific offset within a table structure.
- `copy_words_from_routine`: Calls another routine repeatedly in a loop, storing the returned word values into a destination table at specific offsets.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_adjust_value`: Processes a word value by checking specific bit patterns and adjusting it based on comparison results, returning the modified value.
- `compare_and_modify_coordinates`: Compares coordinate values in pairs, modifies them based on comparison outcomes, and returns the adjusted result.
- `populate_coprocessor_data`: Copies data from a global variable to a memory area, then populates that area with structured multi-byte values in a repeating pattern.
- `copy_structured_data`: Copies words from a source pointer to specific offsets within a global structure, adjusting the destination index based on an input value.
- `update_offset_table`: Stores a value and several increments of that value plus a constant into various locations within a global structure.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `frag_bsr_jmp`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `initialize_sprite_tables_2`: Initializes sprite table pointers by loading a fixed address into a global variable, calling two subroutines, and then setting multiple hard.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_movea_move_jsr`: Short code fragment that copies a fixed memory address to a5, then copies the memory at an offset from a5 to d7, then calls another routine.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then returns.
- `clear_memory_blocks`: Copies a value from a global variable and then performs a nested loop to zero out multiple blocks of memory.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then returns.

### Ruff 'N' Tumble (1994)(Renegade)[cr PDX](Disk 1 of 2)[t +17 ATX].adf bytes 35328-36352 (code never loaded by a reference run)

- `bitwise_or_store`: Performs a bitwise OR between a word and a byte, then stores the result into a structure.
- `calculate_scaled_value`: Performs a series of shifts and multiplications on values from a structure to calculate a result, which is then clamped between zero and a maximum value.
- `update_index_and_value`: Updates a value in a structure using a multiplication and shift based on a byte from another memory location, then increments an index or wraps it around.
- `decrement_and_call_routine`: Decrements a value in a structure using a calculation involving three other bytes, and calls a function via a pointer if a counter reaches zero.
- `reset_structure_parameters`: Clears several bytes in a structure and initializes them using values from a pointer stored within that structure.
- `load_character_data`: Loads character data from a table into a structure and updates several related fields, including a pointer and specific byte values.
- `update_pointer_and_attributes`: If a value has changed, it calculates a new pointer based on an index and copies multiple attributes from that pointer's location into a structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_cmp_beq_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a location in the code, then branches if the last result was zero, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_unlk_tst_movem_rts`: Short code fragment that removes the stack frame held in a6, then tests d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_eor_dbra_andi_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
