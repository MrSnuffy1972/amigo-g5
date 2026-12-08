# Game 635 (Rick Dangerous): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00635). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (924292 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 96 raw-word lines |
| Functions named and described | pass, 194 of 194 named (0 author symbols), 194 of 194 described (47 by rule, 14 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2596 of 2596 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 7680 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4607 of 4613 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 21832 |
| code | 31926 |
| data | 625050 |
| padding | 748 |
| unused | 244736 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rick Dangerous.adf:bootblock | 1 | 56 | 1 |
| logged disk load from Rick Dangerous.adf boot-block load | 1 | 215 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 475 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3867 | 156 |
| Rick Dangerous.adf bytes 226304-226816 (code never loaded by a reference run) | 1 | 0 | 0 |
| Rick Dangerous.adf blocks 2-15 (bytes 1024-8192) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |

## Cases handled

- Rick Dangerous/Rick Dangerous.adf: custom-format (non-DOS) disk, 1280 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run play-long-joy slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121382 of its 121382 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-keys slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121382 of its 121382 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-mixed slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121382 of its 121382 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Rick Dangerous/Rick Dangerous.adf: the boot block reads 14848 bytes from disk offset 522240 to an address (found statically); recovered as a unit
- runtime segment an address: 380 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2216 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Rick Dangerous/Rick Dangerous.adf: bytes 226304-226816 look like code no run loaded: recovered position-independently (load address unknown)
- Rick Dangerous/Rick Dangerous.adf: 2 logged loads cover 15360 bytes of the image
- Rick Dangerous/Rick Dangerous.adf: 34 track-loaded blocks found in recovered runtime segments and classified through them
- Rick Dangerous.adf blocks 2-15 (bytes 1024-8192) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 7168 bytes decode)
- Rick Dangerous/Rick Dangerous.adf: blocks 17-17 (bytes 8704-9216) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.50)
- Rick Dangerous/Rick Dangerous.adf: blocks 20-186 (bytes 10240-95744) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.29)
- Rick Dangerous/Rick Dangerous.adf: blocks 188-327 (bytes 96256-167936) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.60)
- Rick Dangerous/Rick Dangerous.adf: blocks 357-364 (bytes 182784-186880) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.77)
- Rick Dangerous/Rick Dangerous.adf: blocks 367-374 (bytes 187904-192000) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.65)
- Rick Dangerous/Rick Dangerous.adf: blocks 377-384 (bytes 193024-197120) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.86)
- Rick Dangerous/Rick Dangerous.adf: blocks 386-416 (bytes 197632-213504) outside the filesystem hold data, not code (opcode density 0.026, entropy 5.42)
- Rick Dangerous/Rick Dangerous.adf: blocks 653-653 (bytes 334336-334848) outside the filesystem hold data, not code (opcode density 0.008, entropy 1.53)
- Rick Dangerous/Rick Dangerous.adf: blocks 843-907 (bytes 431616-464896) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.54)
- Rick Dangerous/Rick Dangerous.adf: blocks 915-915 (bytes 468480-468992) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 923-923 (bytes 472576-473088) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 931-931 (bytes 476672-477184) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 939-939 (bytes 480768-481280) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 947-947 (bytes 484864-485376) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 955-955 (bytes 488960-489472) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 963-963 (bytes 493056-493568) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 971-971 (bytes 497152-497664) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 979-979 (bytes 501248-501760) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 987-987 (bytes 505344-505856) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 990-1019 (bytes 506880-522240) hold 1 packed streams (RNC2: Rob Northen RNC2 Compressor) found by scanning, 93% of the bytes
- Rick Dangerous/Rick Dangerous.adf: blocks 1051-1051 (bytes 538112-538624) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1059-1059 (bytes 542208-542720) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1067-1067 (bytes 546304-546816) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1075-1075 (bytes 550400-550912) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1083-1083 (bytes 554496-555008) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1091-1091 (bytes 558592-559104) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1099-1099 (bytes 562688-563200) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1107-1107 (bytes 566784-567296) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1115-1115 (bytes 570880-571392) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1123-1123 (bytes 574976-575488) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1131-1131 (bytes 579072-579584) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1139-1139 (bytes 583168-583680) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1147-1147 (bytes 587264-587776) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1155-1155 (bytes 591360-591872) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1163-1163 (bytes 595456-595968) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1171-1171 (bytes 599552-600064) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1179-1179 (bytes 603648-604160) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1187-1187 (bytes 607744-608256) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1195-1195 (bytes 611840-612352) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1203-1203 (bytes 615936-616448) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1211-1211 (bytes 620032-620544) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1219-1219 (bytes 624128-624640) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1227-1227 (bytes 628224-628736) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1235-1235 (bytes 632320-632832) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- Rick Dangerous/Rick Dangerous.adf: blocks 1243-1759 (bytes 636416-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.87)
- RAMSCAN: 5 confirmed routine segment(s) from the run-end RAM image, 52 bytes, added as run-time units
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts
- 2 never-loaded region(s), 7680 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 98304 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Rick Dangerous.adf:bootblock

- `configure_io_and_loop_disk_read`: Sets parameters in a structure pointed to by a1, including a length of 65536, a source address of an address, and a destination address of 4096, then calls a library routine and enters a loop that repeats this process until a byte at offset 31 of the structure is non-zero.

### logged disk load from Rick Dangerous.adf boot-block load

- `copy_block_with_alignment_fixups`: Copies a block of data between buffers, adjusting the source and destination pointers to even addresses before copying runs of longwords.
- `initialize_data_buffers`: Loads a byte from an offset of 1 of a3 into d6, performs bitwise rotations and moves, calls three different routines with a2 as a pointer to various offsets, and then enters a loop that decrements d0 and branches back to a previous instruction.
- `decode_and_fill_table`: Reads a count from a routine, fills a stack buffer from another routine, then iterates over a stack buffer and a table, writing bit masks and derived values into table entries based on matching bytes.
- `extract_flag_bit_from_table`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `tiny_moveq_moveq`: Small routine of 2 instructions that loads 255 into d0, then loads 16 into d1.
- `mask_and_conditional_call`: The routine masks a word from a register with a word from a register and, if a byte from a register is less than a byte from a register, it calls another routine and uses its returned word as the result; otherwise it returns the masked word.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `accumulate_32bit_from_bytes`: The routine reads four consecutive bytes from a pointer in a register and builds a 32-bit value in a register by concatenating each byte into the result.
- `decode_and_fill_table_2`: Calls another routine to retrieve a count, then fills a stack-based buffer with bytes from that routine.
- `build_and_execute_jump_table`: Copies ten words from a table to the stack and then jumps to the address stored at the top of the stack.
- `restore_registers_from_stack`: Moves the value in d1 to a location on the stack, restores d0-d7 and a0-a7 from the stack, and returns.
- `clear_bytes_dbra_restore_regs_return`: Clears d0 plus one bytes starting at a6, stores a5 above the return address, restores all registers from the stack, releases the frame and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_blocks`: copies a block of data from a source pointer to two different destination memory areas using a loop.
- `reset_hardware_and_globals`: Sets several global variables and hardware registers to zero or specific constant values.
- `evaluate_table_and_branch`: Checks a value in a table via an index and either calls another routine or updates a global variable and a status flag.
- `reset_and_evaluate_table`: Calls a routine to reset hardware and globals, then performs a series of conditional calls based on the values of global variables and a table.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_btst_move_rts`: Short code fragment that tests bit d0 of d5, then copies an address to a fixed memory address, then returns.
- `process_bitfield_flags`: iterates through bits of a value to check specific flags and updates a global structure with values from a table based on those flags.
- `initialize_memory_tables`: clears several memory ranges, populates a table with specific values derived from an index, and fills a sequence of bytes with a repeating pattern.
- `parse_compressed_data_stream`: Decodes a custom compressed byte stream by interpreting control codes to expand data, handle jumps, and populate a lookup table.
- `set_byte_at_pointer`: Stores a single byte into the memory location pointed to by a register.
- `parse_bytecode_stream`: Iterates through a data stream to decode custom instruction bytes, updating internal counters and state structures.
- `process_conditional_byte`: Compares a byte from a pointer against several values and updates a table or a global byte based on the result.
- `manage_indexed_data`: Uses a byte from a structure to index into a table, updates several counters, and returns a calculated offset.
- `configure_hardware_registers`: Writes values to a structure, modifies hardware registers for DMA and interrupts, and sets up a pointer to a routine.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6.
- `update_display_parameters`: Checks a bit flag in a structure, then writes four values to a memory location pointed to by a field within that structure.
- `step_and_clamp_counter`: Adds a signed byte value to a counter and clamps the result if it falls below zero or exceeds a specified limit.
- `update_min_value_and_pointer`: Compares two byte values, updates a byte in a structure with the minimum of the two, and stores a routine address in that structure.
- `frag_tst_bne_lea_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a6, then returns.
- `increment_accumulated_value_2`: Adds two bytes together, stores the result in a global variable, and updates a structure if the result is negative.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_iterative_subroutine_calls`: Calls a routine twice, then enters a loop that calls the same routine seven times while incrementing a value in a register and adjusting a pointer in a0 by an offset of thirty.
- `update_string_table`: Iterates through a two-dimensional data structure to perform character-based replacements and pattern matching.
- `redraw_cursor_and_name_buffer`: Converts the grid cursor position d2/d3 and the name-entry index d7 into screen coordinates and calls the draw routine three times to redraw the cursor, the name buffer and the current character.
- `write_cia_registers`: Performs binary coded decimal arithmetic on two registers, writes a fixed value to a memory location, and then writes two specific values to a hardware register.
- `update_keyboard_registers`: Reads from a hardware register, tests a bit, and conditionally updates multiple CIA registers including keyboard serial data and interrupt control.
- `process_input_state`: Evaluates bits within a global variable and hardware input registers to calculate and store new values into a routine address and a global byte.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then returns.
- `increment_and_reset_global`: Increments a global variable, calls two other routines, and then sets that same global variable to a fixed value.
- `frag_move_cmpi_blt_cmp_beq_clr_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares a fixed memory address with 1, then branches if the comparison was less, then compares d0 with a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then copies the top of the stack to d0, then returns.
- `frag_cmpi_blt_bchg_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the comparison was less, then flips bit 7 of a fixed memory address (5 times in a row), then returns.
- `setup_blt_registers`: Writes several constant values to a series of registers and memory locations, including hardware registers for DMA and bitplane operations.
- `shift_color_data`: Iterates through a source table and stores the left-shifted values into a global variable array.
- `modify_and_test`: Increments a data register by 51, toggles a bit in another data register, tests a bit in a memory location using the first register as an offset, modifies a memory location through a pointer with a constant offset, and performs additional bit operations on memory locations.
- `transform_color_table`: Zeros out a table and then performs a multi-pass transformation on sixteen words by applying conditional increments based on bitmasks and shifting values.
- `transform_and_copy_table`: Copies a block of memory to itself, then performs bitwise reductions on a sixteen-word table before shifting the results left and storing them in a global variable.
- `calculate_offset_and_call`: Calculates a value based on shifts and additions using registers d0, d1, and d2, then calls another routine.
- `traverse_linked_list_structure`: Iterates through a linked list of data structures by following pointers until a null terminator is reached.
- `copy_structured_data_loop`: Reads a byte from a buffer, checks if it is the end marker, and if not, calculates an offset by shifting the value left by five, adds it to a base address, and calls another routine to copy data to the resulting destination before incrementing the source pointer and looping.
- `copy_structured_data`: Copies a series of bytes from a source buffer to a destination buffer using a non-contiguous pattern of offsets.
- `initialize_global_values`: Stores two specific longword values into two consecutive global variables.
- `update_obfuscated_values`: Performs bitwise shifts and arithmetic operations to update two global variables based on their current contents.
- `frag_move_lea_andi_dbra_rts`: Short code fragment that copies 522 to d0, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d1, then masks d1 with 127, then copies d1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `execute_conditional_calls`: Checks specific bits in a byte and conditionally calls another routine multiple times or once based on those bits.
- `validate_sprite_data`: Scans memory ranges to validate sprite data structures and updates bitfield data based on specific conditions.
- `initialize_sprite_object`: Populates a data structure with attributes and coordinate information loaded from a lookup table based on an input index.
- `execute_complex_loop`: Executes a series of calls to another routine within a loop that performs conditional arithmetic and bitwise checks on a return value to update a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `assign_global_pointers`: Sets several global variables to specific addresses and values, then calls another routine.
- `process_data_table`: Iterates through a table using a pointer to perform conditional updates and assignments to global variables.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `execute_sequence_of_calls`: Performs a sequence of calls to another routine using two different base addresses derived from a global pointer and bit-changed values.
- `execute_bytecode_loop`: Decrements a value, then enters a loop that executes a routine multiple times while checking a global variable and performing blitter operations.
- `execute_bytecode_loop_alt`: Increments a value, then enters a loop that executes a routine multiple times while checking a global variable and performing blitter operations.
- `reset_and_call_routine`: Sets a function pointer to zero, clears a global variable, and then performs several calls to another routine.
- `execute_nested_loop_calls`: Executes a routine within a nested loop structure, continuing to iterate as long as the return values of the called routines are non-zero.
- `configure_blt_hardware`: Updates hardware registers for bitplane transfers and waits for the DMA controller to complete operations.
- `load_lookup_table`: Copies large blocks of data from a lookup table into a destination memory area using nested loops.
- `copy_structured_data_2`: Copies a series of bytes from a source table to a destination table using specific non-contiguous offsets.
- `wait_for_bit_clear`: Polls a global variable until a specific bit is cleared, then writes several values to global variables and hardware registers.
- `clear_status_bits`: Clears the lowest bit of two bytes at offsets 22 and 28 from a pointer in a register.
- `reset_data_structures`: Iterates through a list of structures, setting specific word offsets within each structure to zero.
- `update_flag_byte`: Sets a bit in a byte at a specific offset from a pointer based on the state of a bit in a global variable.
- `zero_list_elements_2`: Iterates through a list of structures by following a pointer and sets two word-sized offsets to zero for each element until a terminator is reached.
- `frag_move_lea_bra`: Short code fragment that copies 0 to the memory at an offset from a0 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `update_blt_graphics_table`: Iterates through a table of structures, checking flags and bitmasks to perform a series of Blitter transfers.
- `process_virtual_machine_bytecode`: Iterates through a table of instruction descriptors to execute a custom bytecode interpreter.
- `reset_game_state_variables`: Clears several global variables and sets specific memory locations to zero, six, or two hundred fifty-five.
- `clear_and_call_routine`: Calls another routine and then sets a global pointer to zero.
- `process_bcd_value`: Performs BCD adjustments and arithmetic operations on a value passed in a register and stores the results in multiple global variables.
- `clear_and_call_routine_2`: Checks if a function pointer is non-zero, calls it, and then sets that pointer to zero.
- `execute_and_clear_function_pointer`: Checks if a global function pointer is non-zero, executes the routine it points to, and then clears the pointer to zero.
- `clear_and_execute_callback`: Checks if a global pointer is non-null, executes the routine at that address, and then clears the pointer to null.
- `fill_memory_pattern`: Fills a memory range starting at a pointer with a repeating pattern of bytes.
- `load_table_entry_to_globals`: Calculates an offset into a table using a multiplier and loads a series of words and a longword into global variables.
- `copy_and_initialize_data`: Copies a block of memory from one location to another using a loop and then initializes several global variables and pointers with values from a data structure.
- `frag_movem_movea_bsr_move_bchg_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then calls another routine, then copies a fixed memory address to d0, then flips bit 15 of d0, then copies d0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_global_bytes`: Calls a routine, writes the value 255 to four consecutive bytes starting at a global address, calls four other routines, and returns.
- `clear_memory_blocks`: Clears four large, non-contiguous blocks of memory by writing zeros to them in a loop.
- `update_table_index`: Updates a global index and pointer based on values read from a table, including conditional logic for resetting offsets and updating a secondary pointer.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `decrement_and_update_timer`: Decrements a global variable and, if it reaches zero, calculates a value using subtraction and stores it in a global word.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 0 to the memory at an offset from a0, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `initialize_specific_values`: Sets a global variable to two hundred fifty-five, assigns a constant to another global, and stores a specific value into a third global.
- `frag_move_lea_bsr_rts_2`: Short code fragment that copies 0 to the memory at an offset from a0, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `process_and_clear_bcd`: Checks if a global word is non-zero, calls a routine to process a BCD value, clears the global word, and then calls another routine with a value from a global word.
- `execute_conditional_callback`: Checks a global variable and a numeric range before conditionally calling another routine and potentially performing a bitwise check on a structure member.
- `clear_all_globals`: Resets a large number of global variables, pointers, and memory locations to zero or specific constant values.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address (6 times in a row), then returns.
- `assign_function_pointers_4`: Calls another routine and then assigns several values and addresses to various global variables and pointers.
- `reset_system_state_2`: Clears multiple global variables and resets various system state flags and routine pointers to zero or specific constant values.
- `reset_state_and_check_flag`: Clears several global variables and sets a specific memory location to a constant value before performing a conditional check on a global byte.
- `update_offset_variable`: Adjusts a global variable by adding or subtracting eight based on the value of a pointer and performs conditional checks on a numeric range.
- `manage_recursive_table`: Checks a global flag to decide whether to traverse a table of pointers recursively.
- `return_concatenated_registers`: Calls another routine and returns the concatenated values of two registers.
- `update_global_flags`: Calls another routine and, if a condition is met, updates a global variable and sets a specific bit in another global variable.
- `frag_tst_bne_andi_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then masks the condition codes with 254, then returns.
- `check_range_bounds`: Compares two short integers against two separate ranges defined by values stored within a structure.
- `frag_andi_rts`: Short code fragment that masks the condition codes with 254, then returns.
- `validate_range_bounds`: Checks if a value derived from a global variable and a pointer falls within two specified ranges defined by other global variables.
- `check_bit_and_bounds`: Verifies if a specific bit is set in a memory location calculated from two registers and checks if other registers fall within specific global bounds.
- `update_tile_attribute_data`: Calculates a memory offset using bitwise operations on registers and updates a series of bytes within a data table.
- `frag_move_lea_bsr_rts_3`: Short code fragment that copies an address to the memory at an offset from a0, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `frag_move_lea_bsr_rts_4`: Short code fragment that copies an address to the memory at an offset from a0, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `frag_move_rts_4`: Short code fragment that copies 6 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 6 to a fixed memory address, then copies 255 to a fixed memory address, then returns.
- `update_structure_index`: Checks a value in a structure, and if a condition is met, increments a field and retrieves a value from a table via a pointer.
- `execute_conditional_callback_2`: Calls a routine and then executes a series of other routines if a specific carry flag is set.
- `process_table_entry`: Retrieves a value from a table using an index stored in a structure, updates the index, and calls another routine.
- `frag_bsr_rts_3`: Short code fragment that calls another routine, then returns.
- `frag_moveq_bsr_rts`: Short code fragment that loads 0 into d0, then calls another routine, then returns.
- `frag_moveq_bsr_rts_2`: Short code fragment that loads 1 into d0, then calls another routine, then returns.
- `frag_moveq_bsr_rts_3`: Short code fragment that loads 3 into d0, then calls another routine, then returns.
- `frag_moveq_bsr_rts_4`: Short code fragment that loads 2 into d0, then calls another routine, then returns.
- `update_structure_data`: Updates values within a structure based on a counter, performing different arithmetic and calls depending on whether the counter is zero.
- `frag_move_subi_rts`: Short code fragment that copies an address to the memory at an offset from a0, then subtracts 2 from the memory at an offset from a0, then returns.
- `calculate_and_update_data`: Performs a calculation using a register value and a constant, stores the result in a structure, and calls other routines based on a boolean result.
- `update_entity_state_and_position`: Updates an entity's internal index and pointer based on a lookup table, while incrementing and checking coordinate bounds.
- `reset_entity_timer_on_flag`: Sets a four-byte value at an offset from a pointer to zero, then checks a specific bit in a byte at another offset; if that bit is set, it writes a constant value to the same four-byte location.
- `set_entity_timer_by_flag`: Clears the longword at offset 34 of the structure in a0 and, when bit 7 of the byte at offset 70 is set, stores 35616 there instead; it then calls another routine that updates position and timer with d0 set to 1.
- `frag_move_bsr_rts`: Short code fragment that copies 2 to d0, then copies 0 to the memory at an offset from a0, then calls another routine, then returns.
- `set_entity_frame_and_update`: Stores the constant 3360 into the longword at offset 34 of the structure in a0, replaces it with 38304 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 cleared to 0.
- `set_entity_frame_alt_and_update`: Stores the constant 3360 into the longword at offset 34 of the structure in a0, replaces it with 38304 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 set to 1.
- `frag_move_bsr_rts_2`: Short code fragment that copies 2 to d0, then copies 3360 to the memory at an offset from a0, then calls another routine, then returns.
- `set_entity_range_frame_and_update`: Stores the constant 6720 into the longword at offset 34 of the structure in a0, replaces it with 41000 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 cleared to 0.
- `set_entity_range_alt_and_update`: Stores the constant 6720 into the longword at offset 34 of the structure in a0, replaces it with 41000 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 set to 1.
- `frag_move_bsr_rts_3`: Short code fragment that copies 2 to d0, then copies 6720 to the memory at an offset from a0, then calls another routine, then returns.
- `set_entity_range_frame_and_update_2`: Stores the constant 6720 into the longword at offset 34 of the structure in a0, replaces it with 41000 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 cleared to 0.
- `set_entity_range_alt_and_update_2`: Stores the constant 6720 into the longword at offset 34 of the structure in a0, replaces it with 41000 when bit 7 of the byte at offset 70 is set, then calls the position-and-timer update routine with d0 set to 1.
- `frag_move_bsr_rts_4`: Short code fragment that copies 2 to d0, then copies 10080 to the memory at an offset from a0, then calls another routine, then returns.
- `update_entity_position_and_timer`: Updates an entity's coordinate fields using 32-bit fixed-point arithmetic and modifies internal timer or counter values.
- `accumulate_structure_value_2`: Increments a field in a structure, performs a 32-bit arithmetic operation using a table, and adds a value to a long field in the structure.
- `frag_bsr_bcc_move_bra`: Short code fragment that calls another routine, then branches if the carry flag is clear, then copies 80 to d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bcc_bra`: Short code fragment that calls another routine, then branches if the carry flag is clear, then calls another routine, then jumps to another point in the code.
- `update_entity_spatial_state`: Updates an entity's coordinate offsets and internal counters based on conditional checks.
- `recursively_calculate_offset_accumulation`: This routine uses recursion to traverse a structure based on comparison of two short integer fields, incrementing a counter at a specific offset during each step.
- `accumulate_structure_value_3`: Updates a long field in a structure by adding a value retrieved from a table based on conditional checks and byte values.
- `update_structure_field`: Modifies a structure by updating a counter and adding values from a table to a long field based on specific conditions.
- `update_and_accumulate_value`: Resets a short field, increments a counter, and adds a value from a table to a long field in a structure based on conditional checks.
- `update_entity_position_and_state`: Updates an entity's coordinate offsets and internal counters based on conditional checks.
- `update_entity_physics_and_counters`: Updates an entity's movement coordinates, direction flags, and internal counters based on conditional checks.
- `update_entity_state_and_accumulator`: Modifies an entity's status flags, direction, and internal counters based on conditional checks.
- `frag_tst_beq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_subi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 2 from d6, then jumps to another point in the code.
- `update_entity_state_and_accumulate_offset`: Updates an entity's internal counters and state flags based on conditional checks and table lookups.
- `frag_cmp_ble_tst_bne_bra`: Short code fragment that compares d6 with a fixed memory address, then branches if the comparison was less or equal, then tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_subi_cmpi_ble_bra`: Short code fragment that subtracts 2 from the memory at an offset from a0, then compares the memory at an offset from a0 with 0, then branches if the comparison was less or equal, then jumps to another point in the code.
- `update_structure_field_with_table_offset`: Copies a word from one offset to another within a structure and toggles a short value between zero and a specific constant.
- `accumulate_structure_value`: Updates a value in a structure by adding an offset derived from a table based on various conditional checks and byte values.
- `accumulate_offset_value`: Adds a value from a global table to a longword in a structure, using different source values based on the contents of specific bytes within that structure.
- `accumulate_value_with_offset`: Adds a value from a global variable to a longword in a structure, applying an additional offset if a specific byte in that structure is non-zero.
- `increment_accumulated_value`: Adds a value from a global variable to a longword in a structure, optionally adding an offset if a specific byte in that structure is non-zero.
- `initialize_structure_data`: Sets specific bytes and words within a structure and performs BCD arithmetic via multiple routine calls.
- `search_table_for_bounds_2`: Validates bounds against global variables or iterates through a table of descriptors to find an entry matching specific range criteria.
- `search_bounds_table`: Iterates through a table of values to find an entry that satisfies specific range comparisons against values stored in a structure.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `frag_movem_ori_rts`: Short code fragment that restores saved registers from the stack, then merges 1 into the condition codes, then returns.
- `frag_movem_andi_rts`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `check_coordinate_bounds`: Compares two 16-bit values in d0 and d1 against four 16-bit values in a structure and sets or clears the carry flag based on the result.
- `verify_multiple_ranges`: Performs several range checks by comparing values derived from global variables and pointers against bounds stored in a structure.
- `frag_move_movea_bset_rts`: Short code fragment that copies a1 to the stack, then copies the memory at an offset from a0 to a1, then sets bit 7 of the memory at an offset from a1, then copies the top of the stack to a1, then returns.
- `calculate_composite_collision_mask`: Computes a bitmask by performing bitwise OR operations on multiple bytes retrieved from a table using various offsets.
- `update_collision_mask`: Performs a bitwise OR of multiple bytes retrieved from a table using offsets, applies bitwise AND operations with specific masks, and updates a global variable with the result.
- `update_masked_global`: Calculates a bitmask using different table offsets based on a bit test and applies it to a global variable.
- `mask_global_variable`: Calculates a bitmask by performing bitwise OR operations on several bytes from a table and applies it to a global variable.
- `execute_multiple_routines`: Calls multiple routines in sequence and performs conditional operations based on global variable values, including checks on memory locations and bit tests.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 29183 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_bsr_lea_clr_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then clears a fixed memory address, then returns.
- `copy_memory_block`: Copies a block of sixteen words from one location to another and toggles a global byte.
- `modify_registers_and_memory`: Increments a register, modifies a byte in a register, performs a bit test on a memory location, and writes to a memory location using an indexed calculation.
- `mask_bytes`: Performs a bitwise AND operation on two consecutive bytes using a constant mask.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `process_nested_loops`: Executes nested loops that check specific bits in registers and perform repeated routine calls.
- `copy_data_block`: Copies a block of data from a source table to four destination memory locations using a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_tst_movem_rts`: Short code fragment that copies the top of the stack to d0, then tests d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_movem_rts`: Short code fragment that tests d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a5, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
