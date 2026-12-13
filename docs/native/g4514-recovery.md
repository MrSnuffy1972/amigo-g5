# Game 4514 (NewYorkWarriors v1.1 0705): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04514). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2044082 top-level bytes in 102 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 60 raw-word lines |
| Functions named and described | pass, 643 of 643 named (0 author symbols), 643 of 643 described (327 by rule, 273 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3454 of 3454 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12931 of 12985 instructions identical in start and length, 26 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 691609 |
| code | 43094 |
| data | 1309360 |
| padding | 19 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 404 | 54 |
| z | 3 | 11225 | 418 |
| datafont | 1 | 2 | 1 |
| objects1 | 3 | 68 | 1 |
| objects2 | 3 | 30 | 1 |
| objects3 | 3 | 82 | 1 |
| objects4 | 3 | 7 | 1 |
| objects5 | 3 | 7 | 1 |
| objects6 | 3 | 15 | 1 |
| objects7 | 3 | 7 | 1 |
| objects8 | 3 | 19 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 64 | 53 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 686 | 52 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 286 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 50 | 29 |

## Cases handled

- NewYorkWarriors_v1.1_0705/NewYorkWarriors_v1.1_0705.hdf: hard-disk image (AmigaDOS OFS, 2336 blocks): its filesystem parses and all 95 files in it are byte-identical to the extracted tree NewYorkWarriors_v1.1_0705_hdf, which is recovered file by file; no block outside the filesystem holds data
- NewYorkWarriors_v1.1_0705/NewYorkWarriors_v1.1_0705_hdf/NewYorkWarriors/data/level/level3.m: high-entropy data file (7.72 bits/byte), classified as packed data
- NewYorkWarriors_v1.1_0705/NewYorkWarriors_v1.1_0705_hdf/NewYorkWarriors/data/level/level8.m: high-entropy data file (7.60 bits/byte), classified as packed data
- 7 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `load_and_launch_game_module`: Opens the exec library, then opens a second library by name and allocates 54200 bytes of chip memory.
- `frag_clr_movea_adda_jmp`: Short code fragment that clears d0, then copies a5 to a4, then adds 76554 to a4, then jumps to another point in the code.
- `frag_pea_move_rts`: Short code fragment that pushes the address of a location in the code onto the stack, then copies a fixed memory address to the stack, then returns.
- `tiny_tst_rts`: Small routine of 2 instructions that tests d0, then returns.
- `frag_move_movea_jsr_addq_rts`: Short code fragment that copies a2 to the stack, then copies d2 to a1, then copies a location in the code to a2, then calls another routine, then copies the top of the stack to a2, then adds 4 to the top of the stack, then returns.
- `frag_subq_move_dbra_rts_2`: Short code fragment that subtracts 1 from d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_bsr_moveq_lea_movea_jsr_movem_rts`: Short code fragment that calls another routine, then loads 120 into d0, then loads the address of a location in the code into a0, then copies a fixed memory address to a1, then copies a location in the code to a2, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_movea_moveq_eor_dbra_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads 119 into d0, then exclusive-ors d0 into the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_move_andi_addq_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then masks d2 with an address, then copies d2 to the memory at an offset from a3, then copies the memory at a0 (advancing a0) to the memory at an offset from a3, then adds 2 to the top of the stack, then returns.
- `frag_tst_btst_bne_move_rts`: Short code fragment that tests a fixed memory address (3 times in a row), then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then copies a1 to the memory at a5, then copies d1 to the memory at a3, then returns.
- `frag_cmpa_bne_addi_rts`: Short code fragment that compares a5 with 0, then branches if the last result was not zero, then adds 88 to the top of the stack, then returns.
- `frag_cmpa_bne_rts`: Short code fragment that compares a3 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_cmpa_bne_addi_rts_2`: Short code fragment that compares a5 with 0, then branches if the last result was not zero, then adds 92 to the top of the stack, then returns.
- `frag_cmpa_bne_rts_2`: Short code fragment that compares a3 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_movem_movea_moveq_jsr_clr_move_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then loads 8 into d0, then loads 0 into d1, then calls another routine, then copies d0 to a0, then clears the memory at a0 (advancing a0), then copies the top of the stack to the memory at a0, then restores saved registers from the stack, then returns.
- `add_value_with_mode_dispatch`: Reads the longword at the address in d1, then branches on the mode word in d3: if zero it adds d2 to the stored value, if one it stores d2 directly and calls a function via a library table to add its return value, otherwise it simply stores d2.
- `call_routine_and_accumulate`: Copies d1 to a1, saves registers, loads a longword from the structure pointed to by a1 into d1, then calls a routine at offset 76 in a library dispatch table with d2 and d3 as arguments.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `tiny_movea_rts`: Small routine of 2 instructions that copies d1 to a1, then returns.
- `frag_move_movea_jsr_addq_rts_2`: Short code fragment that copies a2 to the stack, then copies a location in the code to a2, then copies a1 to a0, then copies d2 to a1, then calls another routine, then copies d0 to d2, then copies the top of the stack to a2, then adds 6 to the top of the stack, then returns.
- `frag_movea_jsr_move_movem_rts`: Short code fragment that copies a location in the code to a2, then copies d2 to a1, then calls another routine, then copies d0 to d1, then restores saved registers from the stack, then returns.
- `allocate_chip_memory_block`: Advances a0 by 5, pushes that address and the constant 16508 onto the stack, then calls AllocMem with size 16508 and no flags.
- `free_memory_and_init_scene`: Frees a memory block by shifting a register value left by two, dereferencing it as a pointer to get the size, and calling exec FreeMem.
- `frag_suba_jmp`: Short code fragment that subtracts a4 from a4, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `init_two_minus2_words_and_pointer_fields`: Writes minus two as a longword at a3, advances a3, stores the new a3 into fields of a4 and a2, writes minus two again, clears a word at a4 offset 386, skips the return address and returns.
- `copy_node_offsets_to_a3_fields`: Reads two pointers from offsets four and eight of the structure at a1; if non-null, copies the longword at offset four of each pointed node into offsets 50 and 54 of a3, then pops the return address.
- `clear_three_longwords_before_a3`: Advances a3 by twelve bytes, then writes the longword value minus one three times at descending addresses using dbra, clearing three longwords, and returns.
- `compute_scaled_time_into_a2_offset`: Loads a pointer from pc-relative memory, multiplies its first longword by 1440, adds the second, scales by 60, adds the third divided by 50, stores the result at offset 198 of a2 and restores registers.
- `set_action_byte_from_flags`: Clears the byte at offset 31 of the structure in a1, then tests bit 1 of the byte at offset 64 from a3; if that bit is set it stores the value 29 into offset 31 and calls another routine.
- `dispatch_via_field_table`: Compares a byte at offset 29 of the structure in a1 against 2 and branches if not equal; otherwise loads a function pointer from a table indexed by d1, sets up argument registers d0, d1, and a0 from offsets 44, 36, and 40 of the structure, loads a base address from an absolute location, and calls through offset 40 of that base.
- `frag_move_btst_bne_bra`: Short code fragment that copies a location in the code to d0, then tests bit d1 of d0, then branches if the last result was not zero, then copies 28 to the memory at an offset from a1, then jumps to another point in the code.
- `load_disk_and_call_handler`: Loads a byte from a PC-relative table indexed by d1, adds 48 to convert it to an ASCII digit, and stores the result at offset 5 of a global string buffer.
- `frag_neg_move_ori_btst_moveq_bchg_seq_r`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then tests bit d7 of d0, then loads 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `toggle_bit_and_increment_counter`: Reads byte 67 of the structure in a3 into d1, clears that bit at a fixed address, then tests the result.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_andi_lea_movea_jsr_move_bset`: Short code fragment that saves registers on the stack, then masks d0 with 3, then loads the address of a location in the code into a0, then copies a fixed memory address to a6, then calls another routine, then copies d1 to an indexed entry from a0, then sets bit d0 of the memory at a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_addi_rts_3`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.

### z

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_movem_move_lea_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a4 to the memory at an offset from a4, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a4 (2 times in a row), then restores saved registers from the stack, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `load_and_register_data_resource`: Calls three library functions to open a file of identifier 1005, read its size, and load it into memory at an offset from a global base.
- `frag_move_lsr_subq_movea_dbra_rts_moveq`: Short code fragment that copies d3 to d0, then copies d3 to d1, then shifts d1 right by 2, then subtracts 1 from d1, then copies d2 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns, then loads 0 into d0, then returns.
- `clear_or_accumulate_table_entry`: If the index in d1 exceeds 8 it calls a library routine at offset minus 42; otherwise if the index is valid it either clears a longword in a table to zero and returns 1, or when a flag in d3 is nonzero adds d2 into that table entry and stores the sum back.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `search_chipmem_table_entry`: Calls a lookup routine with an index from the stack, decrements the result by 1, and if negative returns early.
- `lookup_indexed_table_entry`: Decrements d1 by 1 and if it becomes negative returns zero.
- `copy_bytes_from_table_entry`: Decrements an index in d1 by 1, returns if negative, otherwise indexes into a table at offset -32654 from a4 to load a source pointer and adds the size in d3 to that table entry.
- `copy_words_with_loop`: Tests bit 1 of the value in a0 and branches if set; otherwise copies words from the address in a0 to the address in a1 for a count derived by halving d3 minus one, using a dbra loop that decrements d1 each iteration.
- `frag_move_lsr_subq_movea_dbra_rts`: Short code fragment that copies d3 to d0, then copies d3 to d1, then shifts d1 right by 2, then subtracts 1 from d1, then copies d2 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `initialize_gameplay_loop`: Sets up the game state by initializing a countdown timer to 830, a round counter to 1, and a frame limit to 900.
- `run_countdown_round_loop`: Initializes game state variables including a countdown timer set to 830, a round counter at 1, and a frame limit of 900, then calls initialization routines for entities and resources.
- `run_countdown_frame_loop`: Runs a loop that increments a 16-bit counter at offset -32576 from a4 by six while it is below 1928, derives a secondary value from a global at offset -29006 minus 140 and stores it at offset -32578, then calls six sub-routines each iteration.
- `run_countdown_round_loop_2`: Initializes game state variables including a countdown timer set to 830, a round counter at 1, and a frame limit of 900, then calls initialization subroutines.
- `frag_movem_moveq_bra`: Short code fragment that saves registers on the stack, then loads 1 into d0, then jumps to another point in the code.
- `advance_frame_scroll_view`: Advances a double-buffered pointer ring by swapping current and previous pointers, then writes four 32-bit entries at offset 170 of the active buffer with a packed position value incremented by 40 each step.
- `process_input_command_codes`: Reads a 16-bit code from a global input buffer, clears it, and advances a string pointer if a multi-byte sequence is active.
- `update_scroll_and_sprite_pool`: Updates a global scroll position based on input flags, culls sprites from a 75-slot pool that fall outside the viewport boundaries, and invokes update or despawn callbacks for active entities.
- `find_matching_resource_entry`: Loads a pointer from a global variable, advances it by 4, reads a word from another global offset, then iterates through longword entries.
- `frag_subq_bra`: Short code fragment that subtracts 8 from a0, then jumps to another point in the code.
- `call_avail_mem`: Library stub: loads its arguments and the exec library base, calls AvailMem and returns its result to the caller.
- `frag_movem_lea_clr_cmpi_bne_rts`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a4 into a2, then clears the memory at a2, then compares the memory at a2 with 64, then branches if the last result was not zero, then clears the memory at an offset from a4, then restores saved registers from the stack, then returns.
- `initialize_game_systems`: Calls an initialization routine, checks the processor type flag and stores the result in a global word, then retrieves the current task pointer and sets its successor node to minus one.
- `frag_movea_rts`: Short code fragment that copies 32766 to a4, then returns.
- `initialize_and_open_input_device`: Calls FindTask to get the current task pointer and stores it into an IO request structure, initializing its fields including a self-referencing linked-list node at offset 20.
- `send_io_request_and_close_device`: Checks whether a longword at offset 18 of a structure relative to a4 is nonzero; if so it writes the value 10 as a word at offset 28 of an IO request block, stores the structure address into the request's data field at offset 40, calls DoIO to execute the request, then calls CloseDevice on the same request block.
- `install_interrupt_server_node`: Initializes an interrupt server node at offset -28672 from a4 by writing type 2 and priority 9, clearing the flags field, storing the base address, and setting the routine pointer to itself.
- `install_copper_interrupt_handler`: If a global pointer at offset -31988 from a4 is zero, stores the address of another routine into it, writes four values to the CIA-A interrupt request register (first 16384, then three times 80), updates the global pointer, pulses bit 7 and toggles bit 3 of CIAB port B data, and finally writes 49152 to the same CIA-A register before returning; otherwise it returns immediately.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then branches if the last result was zero, then copies 16384 to a fixed memory address, then copies d0 to a fixed memory address, then copies 49152 to a fixed memory address, then clears the memory at an offset from a4, then returns.
- `frag_tst_beq_lea_moveq_movea_jsr_clr_rt`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then loads the address of the memory at an offset from a4 into a1, then loads 5 into d0, then copies a fixed memory address to a6, then calls another routine, then clears the memory at an offset from a4, then returns.
- `open_required_system_libraries`: Opens three system libraries (dos.library, graphics.library, intuition.library) via exec.OpenLibrary, storing each returned pointer into consecutive global fields relative to a4; if any open fails it branches to an error-handling path that tears down resources and exits.
- `init_display_bitmaps_views`: Initializes two 320x224 five-plane bitmaps via AllocMem, sets up View structures with dimensions 288x208 at position (12,-8), allocates a 32-color color map and clears its palette entries to zero, then calls a sub-routine to build copper lists and LoadView to display the result.
- `build_viewports_copy_copper_list`: Sets up two view structures by clearing fields at offsets 4 and 8, then calls MakeVPort and MrgCop for each.
- `initialize_two_display_buffers`: Loops twice over two display buffer pointers stored at negative offsets from a4, writing four word values (at offsets 0, 136, 146, and 208) into each buffer as hardware register initialization.
- `initialize_second_display_config`: Loops twice over two display buffer pointers stored at negative offsets from a4, writing nine word values at offsets 0, 134, 146, 150, 154, 158, 162, 166, and 208 into each buffer.
- `allocate_bitmap_planes`: Initializes a BitMap structure at offset 12 of the input pointer, computes the total byte size needed for all planes (width rounded up to 16-pixel boundaries times height times plane count), allocates that memory with AllocMem using clear flags, and fills the planeptr array starting at offset 8 with successive pointers spaced by one plane's worth of bytes.
- `free_bitmap_memory`: Checks whether the pointer in a0 is non-null and has a non-zero field at offset 8, then computes the total size as depth times width times height and calls FreeMem on the memory block stored at offset 8.
- `frag_move_beq_adda_bsr_movea_moveq_jsr`: Short code fragment that copies a0 to d0, then branches if the last result was zero, then copies a0 to the stack, then adds 12 to a0, then calls another routine, then copies the top of the stack to a1, then loads 44 into d0, then calls another routine, then returns.
- `free_all_nonnull_table_entries`: Iterates over 25 slots in a global pointer table starting at offset -28598 from a4, using index doubled and shifted left twice (multiplied by 4) as the byte offset.
- `load_ani_animation_file`: Builds a path by concatenating a four-character prefix, a slash, and a filename from a table indexed by its argument, then opens the file with read access.
- `load_animated_ani_file`: Builds a path from a four-character prefix and a caller-supplied filename, opens it through the DOS, seeks to offset 72 to read a two-byte frame count into a global header area, then allocates a pointer table for that many entries filled with minus one.
- `free_linked_list_entry`: Takes an index in d0, looks up a pointer from a global table indexed by that value doubled and shifted left twice, clears the table slot, then walks the linked list at that address freeing each node whose pointer is neither zero nor negative one via another routine.
- `tear_down_all_game_resources`: If a0 is nonzero it walks a null-terminated pointer table counting entries, freeing each non-null, non-sentinel entry via a helper and finally calling exec.FreeMem on the table itself.
- `initialize_level_state`: Clears 75 entity slots, resets two 28- and 49-entry arrays by zeroing a word at offset 2 of each 28-byte record, loads a level-specific pointer from a table indexed by the current level counter, sets timer and state variables, then calls a setup routine if a secondary pointer is non-null.
- `load_and_sort_sprite_data`: Clears 24 longwords of a global scratch area, reads two word values from a per-level table indexed by a level counter, then loads an animation file via a helper routine.
- `free_allocated_memory_buffers`: Frees two chip memory blocks via exec.FreeMem using pointers and sizes stored at offsets -31916/-31912 and -31896/-31892 from a4, calls a library routine through a pointer at offset -32722, then calls another routine to clear table entries.
- `load_level_data_files`: Checks whether the current level number has changed; if so, constructs a filename by appending the level digit to a base path, opens and reads the primary data file into a buffer, then parses two 16-bit header words from it into paired dimension variables.
- `frag_movea_tst_bne_moveq_move_jsr_beq_r`: Short code fragment that copies a fixed memory address to a6, then tests the memory at an offset from a4, then branches if the last result was not zero, then loads 2 into d1, then copies 40960 to d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `free_two_global_buffers`: Clears a 16-bit global variable, then checks two separate global pointers; if the first is non-null it frees that buffer using a size from another global and zeroes the pointer, then if the second is non-null it frees that buffer with a fixed size of 40960 bytes and zeroes its pointer.
- `allocate_level_data_buffer`: If a previously allocated pointer at offset -31940 from a4 is nonzero, it first frees existing resources by calling a teardown routine.
- `frag_move_beq_movea_jsr_clr_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then branches if the last result was zero, then copies d0 to a1, then copies the memory at an offset from a4 to d0, then copies a fixed memory address to a6, then calls another routine, then clears the memory at an offset from a4 (2 times in a row), then returns.
- `load_font_from_file`: Opens a font file, seeks to offset 90, reads 1434 bytes into allocated memory, patches the font structure fields by subtracting 58 from each pointer and adding the base address, then registers it with AddFont and sets it on a RastPort via SetFont.
- `remove_and_free_font`: Checks whether a global font pointer is non-null; if so it calls RemFont on that pointer, then frees the same memory block with a fixed size of 1434 bytes using FreeMem, and finally clears the global pointer to zero.
- `load_all_animation_files`: Loads six animation files (explosion.ani, flamethrower.ani, jetpack.ani, missile.ani, score.ani, shot.ani) by calling an animation-file loader for each filename string and storing the returned pointer into consecutive global slots in a structure pointed to by a4; if any load returns zero it branches to an error-handling path instead of continuing.
- `free_nine_global_pointers`: Checks nine specific global pointer variables at fixed offsets from a4 (at -29060, -28392, -28346, -28208, -29014, -28300, -27322, -28254, and -28968).
- `spawn_two_player_entities`: Calls cleanup for two entity slots, then for each slot checks spawn availability via a helper routine before initializing a new entity struct with type 4 and inserting it into the free list.
- `deactivate_two_sprite_entries`: Reads two pointers from global variables at offsets -31748 and -31744 relative to a4; for each non-null pointer, clears the global variable, clears bit 0 of the byte at offset 27 in the pointed-to structure, and calls another routine.
- `frag_cmpa_bne_btst_move_bra`: Short code fragment that compares a3 with the memory at an offset from a5, then branches if the last result was not zero, then tests bit 0 of the memory at an offset from a3, then branches if the last result was not zero, then copies the memory at an offset from a3 to d3, then jumps to another point in the code.
- `temporarily_override_sprite_blit`: Stores a fixed buffer address from a4-relative memory into offset 12 of the structure in a3, saves and zeroes the word at offset 24, decrements the word at offset 22 by 15, calls another routine, then restores all three fields and reloads offset 12 from d3 before returning.
- `frag_move_subi_jsr_addi_rts`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a3, then subtracts 15 from the memory at an offset from a3, then calls another routine, then adds 15 to the memory at an offset from a3, then copies d3 to the memory at an offset from a3, then returns.
- `update_entity_timer_and_command_stream`: Toggles bit 1 of the flags word at offset 26 of the entity structure in a3, copies a command stream pointer from offset -32576 to offset -32580 relative to a4, and conditionally calls another routine based on the flag at offset -32586.
- `decrement_entity_timer_at_offset_c`: Calls another routine, then reads a 16-bit value at offset 12 of the entity in a2; if it is zero, branches away.
- `frag_move_beq_cmp_bmi_clr_bra`: Short code fragment that copies the memory at an offset from a2 to d0, then branches if the last result was zero, then compares d0 with the memory at an offset from a3, then branches if the last result was negative, then copies 60 to the memory at an offset from a2, then clears the memory at an offset from a2 (2 times in a row), then jumps to another point in the code.
- `process_entity_timers_and_flags`: Checks global input flags, decrements a timer at offset 20 of the entity in a2 if negative, increments a counter at offset 24 clamped to 75, and conditionally sets a state word at offset 44 of the structure in a3.
- `frag_movea_tst_beq_jsr_addi_move_bra`: Short code fragment that copies a3 to a0, then tests the memory at an offset from a4, then branches if the last result was zero, then calls another routine, then adds 15 to the memory at an offset from a3, then copies the top of the stack to the memory at an offset from a3, then jumps to another point in the code.
- `decrement_entity_timer_check`: Tests bit 4 of the flags at offset 17 of the structure in a2 and a global flag, then decrements the 16-bit timer at offset 20; if it goes negative, reloads it from offset 18 (halved when bit 0 is set), temporarily swaps a pointer at offset 12 of the entity in a3 with a global pointer, adjusts a field at offset 22 by -15, and compares against a global boundary before branching to another routine.
- `frag_movea_tst_beq_jsr_addi_move_bra_2`: Short code fragment that copies a3 to a0, then tests the memory at an offset from a4, then branches if the last result was zero, then calls another routine, then adds 15 to the memory at an offset from a3, then copies the top of the stack to the memory at an offset from a3, then copies 1 to the memory at an offset from a3, then jumps to another point in the code.
- `process_fragment_movement_and_snap`: Clears the word at offset 20 of the structure in a2, then computes a new horizontal coordinate from a global velocity value (tripled) added to the x-coordinate at offset 20 of the structure in a3 and validates it via a tile-lookup call; if the result is zero or equals 4 with no blocking condition, it writes the new x-coordinate back.
- `validate_and_apply_object_movement`: Validates horizontal movement by calling a distance-check routine against a nearby object reference, then applies the new x-coordinate to offset 20 of the structure in a3 if within bounds.
- `frag_move_beq_movea_tst_sub_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to a1, then copies d1 to d0, then tests the memory at an offset from a1, then branches if the last result was zero, then subtracts the memory at an offset from a1 from d0, then jumps to another point in the code.
- `check_horizontal_offset_threshold`: Subtracts the word at offset 20 of the structure in a0 from d0 and takes the absolute value, then compares it against 230.
- `frag_add_tst_beq_moveq_bra`: Short code fragment that adds d1 to d1, then adds the memory at an offset from a4 to d1, then tests the memory at an offset from a2, then branches if the last result was zero, then loads 253 into d1, then adds the memory at an offset from a3 to d1, then jumps to another point in the code.
- `process_fragment_movement_and_snap_2`: Adds the horizontal velocity at offset 22 of the structure in a3 to d1, calls two sub-routines to check collision or boundary conditions, and if movement is allowed updates the horizontal coordinate at offset 22.
- `load_pointer_and_compute_difference`: Loads a long pointer from a global variable into d0 and returns if it is zero; otherwise dereferences it to get a second pointer from offset 8, copies d1 into d0, and subtracts the word at offset 8 of the pointed-to structure from d0 to produce a difference value.
- `update_sprite_direction_animation`: Checks whether the signed difference between a value in d0 and the word at offset 22 of the structure in a3 is less than 160, then conditionally stores a new direction value from a global variable into offset 22.
- `frag_move_bra`: Short code fragment that copies 1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_clr_tst_bne_move_bra`: Short code fragment that clears the memory at an offset from a3, then tests d0, then branches if the last result was not zero, then copies the memory at an offset from a3 to d0, then jumps to another point in the code.
- `advance_sprite_animation_frame_2`: Compares the value in d0 with a word at offset 42 of the structure in a3 and conditionally updates it.
- `load_sprite_entry_and_test_flag`: Computes a table address via PC-relative lea, indexes it with the low word of d0 to load a pointer into offset 4 of the structure in a3, then reads a word from that pointed-to structure into offset 24.
- `frag_move_jsr_beq_movea_rts`: Short code fragment that copies a0 to the memory at an offset from a3, then calls another routine, then branches if the last result was zero, then copies a3 to a0, then calls another routine, then copies d4 to the memory at an offset from a2, then copies the top of the stack to a2, then returns.
- `update_camera_scroll_position`: Updates two global scroll offset values (horizontal at -32578, vertical at -32576 from a4) based on the position of one or two entity structures.
- `check_projectile_target_proximity`: Computes the distance from the current object (a3) to its target by reading coordinates at offsets 20 and 22 of the structure pointed to by a3 offset 12, then iterates over a table of up to 74 entries starting at a4 minus 30928, checking each entry's flags at offset 26 (masking with 4101) and computing its distance relative to the target.
- `compute_absolute_distance_difference`: Loads two 16-bit values from offsets 20 and 22 of the structure in a1, stores them into global variables, subtracts d0 from the first value, takes its absolute value if negative, and compares it against the stored global.
- `frag_cmp_bhi_sub_bpl_neg_bra`: Short code fragment that compares d4 with d2, then branches if the comparison was higher (unsigned), then subtracts d1 from d5, then branches if the last result was not negative, then negates d5, then compares d5 with the memory at an offset from a4, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `frag_cmp_bls_dbra_moveq_movem_rts`: Short code fragment that compares d5 with d3, then branches if the comparison was lower or same (unsigned), then loops back while counting down d6, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `check_bit2_call_and_check_bit1`: Tests bit 2 at offset 26 of the structure in a1; if clear, calls another routine via PC-relative JSR and branches based on the result.
- `frag_movea_tst_bne_move_bra`: Short code fragment that copies the memory at an offset from a3 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 1 to the memory at an offset from a1, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies a3 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies a3 to the memory at an offset from a1, then jumps to another point in the code.
- `shift_animation_frame_history`: Tests bit 7 at offset 27 of the structure in a1; if set and a global flag is zero, it reads a word from offset 42 into d0, then shifts three fields downward in a target structure (offset 28 to 30, 26 to 28, bytes at 17 and 25 to 26 and 27), clears the byte at offset 17, ORs d0 into the word at offset 16, and sets a counter at offset 24 to 50 or 25 depending on whether d0 equals 64.
- `dispatch_callback_with_coordinates`: Checks whether the function pointer at offset 8 of the structure in a1 matches its own address, and if so tests a word at offset 44 of the object in a3.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `scan_objects_for_active_flag`: Saves registers d2-d3 and a2, then loops 74 times (d3 from 74 down to 0) reading long pointers from a table at offset -30928 from a4.
- `test_object_against_bounds`: Reads a pointer at offset 16 of the structure in a0 and exits if null.
- `advance_fragment_and_check_expiry`: Checks a global flag and bit 1 of a status word at offset 26, then sets bit 9 of that status, clears several fields in the linked structure, copies two words from the parent into the fragment, adds 264 to a global value stored at offset 22, and decrements a counter at offset 10.
- `frag_lea_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then copies d0 to the memory at an offset from a4 (2 times in a row), then branches if the last result was zero, then loads the address of a location in the code into a0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `free_three_allocated_buffers`: Reads a pointer from a global variable at a negative offset from a4, calls another routine with that pointer as argument if nonzero, then clears the global.
- `spawn_entity_from_table`: Reads coordinates from a lookup table indexed by a global counter, stores them into two entity structures with flags set, clamps screen offsets to zero if negative, and copies properties between the two entities when a condition flag is nonzero.
- `init_entity_structures`: Initializes two entity structures at offsets from a4, setting pointers, default values for fields (speed 5, direction 1, size 4 or 16 based on a flag), and computing screen positions from a lookup table using a level index.
- `invoke_table_entry_callbacks`: Loops 49 times over a table of 28-byte entries starting at offset -30536 from a4, checking each entry's word at offset 2 for nonzero and its pointer at offset 20 for non-null; when both conditions hold it calls the function pointed to by that pointer with the loop counter in d4 pushed on the stack, then advances to the next entry.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then jumps to another point in the code.
- `update_projectile_position_and_check`: Increments a frame counter at offset 4 of the structure in a2, applies velocity offsets stored at offsets 8 and 10 to update the x and y coordinates, and verifies they remain within screen boundaries defined by global variables.
- `frag_moveq_move_jsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at a2 to d2, then copies the memory at an offset from a2 to d3, then calls another routine, then jumps to another point in the code.
- `decrement_timer_and_invoke_handler`: Decrements a byte at offset 36 of the object in a0 by one, saves registers, copies a0 to a3, reads the word at offset 28 into d0, loads a pointer from offset 24 of the structure in a2 into a0, and calls another routine.
- `frag_clr_movea_moveq_move_jsr_movem_bra`: Short code fragment that clears the memory at an offset from a5, then copies a3 to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `process_sprite_collision_result`: Reads two 16-bit values from offsets 0 and 2 of the structure in a2, adds 4 to the second value, and passes them to a collision-check routine; if the result is zero or the first value equals 2 or 4 it exits early.
- `decrement_timer_check_four`: Loads a base address into a3, decrements a 16-bit counter at offset 18 of the structure in a2, and branches away if it becomes negative.
- `advance_entity_animation_frame`: Compares a value in d0 against 7 and branches away if not equal.
- `update_entity_positions_and_check`: Updates the X and Y coordinates of an entity by adding its velocity, clamps the position within screen boundaries defined by global variables, and stores the new position.
- `compare_distance_against_stored_threshold`: Reads two words from offsets 20 and 22 of the structure in a1 into d4 and d5, stores the words from offsets 4 and 6 of that structure into global variables, subtracts d0 from d4 and takes the absolute value, then compares it against the stored threshold at the first global variable to decide whether the distance is within bounds.
- `clamp_difference_against_threshold`: Computes the difference between d1 and d5, takes its absolute value, and compares it against a 16-bit global threshold loaded from an address relative to a4; branches to an exit if either d4 exceeds d2 or the absolute difference exceeds that threshold.
- `frag_cmp_bls_dbra_bra`: Short code fragment that compares d5 with d3, then branches if the comparison was lower or same (unsigned), then loops back while counting down d6, then jumps to another point in the code.
- `clamp_counter_set_flag`: Clamps a 16-bit value at offset 18 of the structure in a2 to a maximum of 5, then decrements a byte counter at offset 36 of the structure in a1.
- `decrement_counter_check_callback`: Decrements a byte counter at offset 36 of the structure in a1, saves registers d0-d4 and a2-a3, then reads a word from offset 28 into d0 and calls a routine with a pointer from offset 24 of a2.
- `frag_movea_move_ori_jsr_bra`: Short code fragment that copies d0 to a0, then copies the memory at an offset from a2 to d0, then merges 4 into the memory at an offset from a3, then calls the routine whose address is in a0, then jumps to another point in the code.
- `frag_clr_movea_moveq_jsr_movem_bra`: Short code fragment that clears the memory at an offset from a5, then copies a3 to a0, then loads 1 into d0, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `check_tile_type_threshold`: Compares the word at offset 18 of the structure in a2 against 4; if greater, loads the words at offsets 0 and 2 into d0 and d1, increments d1 by 4, and calls another routine to look up a tile map byte.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a2, then returns.
- `clear_timer_and_increment_frame_counter`: Computes a pointer into a global area, clears the word at offset 24 of that pointed-to structure, then checks the word at offset 6 of the object in a2; if nonzero it increments the word at offset 4 of that object and compares against 11 to decide whether to continue or branch away.
- `update_object_position_and_check`: Decrements a countdown field at offset 18 of the object structure in a2, advances its animation frame cycling through values 1 to 15 (wrapping to 12), then moves its x and y coordinates by velocity offsets with screen-edge wrapping using global scroll positions.
- `compute_absolute_distance_difference_2`: Loads words from offsets 20 and 22 of a1 into d4 and d5, copies words from offsets 4 and 6 of a1 into global variables at negative offsets from a4, then subtracts d0 from d4 and takes the absolute value.
- `compare_value_against_threshold`: Compares d4 unsigned against d2 and branches out if higher, subtracts d1 from d5 and takes the absolute value of d5, then compares that result unsigned against a word in a global variable at offset -30536 from a4 and branches out if it exceeds that threshold.
- `frag_cmp_bls_dbra_bra_2`: Short code fragment that compares d5 with d3, then branches if the comparison was lower or same (unsigned), then loops back while counting down d6, then jumps to another point in the code.
- `frag_subq_beq_bmi_btst_bne_ori_bra`: Short code fragment that subtracts 1 from the memory at an offset from a1, then branches if the last result was zero, then branches if the last result was negative, then tests bit 4 of the memory at an offset from a1, then branches if the last result was not zero, then merges 16384 into the memory at an offset from a1, then jumps to another point in the code.
- `decrement_counter_invoke_callback`: Decrements a byte counter at offset 36 of the structure in a1, saves registers d0-d4 and a2-a3, then calls a helper routine with the word at offset 28 of the structure and a pointer from offset 24 of the object in a2.
- `frag_clr_movea_moveq_move_jsr_movem_bra_2`: Short code fragment that clears the memory at an offset from a5, then copies a3 to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `check_object_screen_overlap`: Iterates over up to 75 object pointers from a table at offset -30928 from a4, skipping objects whose flags at offset 26 match mask 1415 or whose field at offset 16 is zero, then tests whether the object's screen position (offsets 20 and 22) overlaps with the rectangle defined by offsets 0 and 2 of the structure in a2 using dimensions from the sub-object at offset 12 indexed by offset 24.
- `check_object_screen_bounds`: Iterates over objects pointed to by a5, testing each against the screen rectangle defined by offsets 0 and 2 of the structure in a2; for overlapping objects it calls a collision-check routine with adjusted coordinates and negates the velocity component at offset 8 or 10 of the structure in a2 when a collision is detected.
- `frag_neg_bra`: Short code fragment that negates the memory at an offset from a2, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a2, then returns.
- `frag_cmpi_beq_rts`: Short code fragment that compares the memory at an offset from a3 with 5, then branches if the last result was zero, then returns.
- `frag_tst_bhi_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the comparison was higher (unsigned), then returns.
- `frag_moveq_lea_tst_beq_adda_dbra_rts`: Short code fragment that loads 7 into d3, then loads 49 into d1, then loads the address of the memory at an offset from a4 into a1, then tests the memory at an offset from a1, then branches if the last result was zero, then adds 28 to a1, then loops back while counting down d1, then returns.
- `clone_fragment_entries_from_template`: Loops over seven fragment slots starting at the structure pointed to by a1, copying each 28-byte entry from the template structure pointed to by a2.
- `advance_projectile_animation_frame`: Loads a projectile object pointer from offset 8 of the structure in a0, decrements its frame timer at offset 24, and when it goes negative advances the animation by shifting state bytes at offsets 26-30 down one slot and loading the next state byte into offset 17.
- `spawn_projectile_from_attacker_2`: Initializes a projectile object pointed to by a1 using attacker data from a3 and attack flags from a5: computes screen position from an animation frame table, derives velocity components from a packed 16-bit value at offset 38 of the attacker structure scaled by eight, stores them at offsets 8 and 10 of the projectile, then conditionally adds extra velocity when bit 4 of the attack flags is set.
- `initialize_projectile_from_attacker`: Initializes a projectile object pointed to by a1 based on attacker data in a3 and attack flags in a5: adjusts velocity components at offsets 8 and 10 using signed byte values from the attacker when a mode flag at offset 44 equals one, then sets frame counter, animation speed, and an update routine pointer depending on bit patterns tested at offset 17 of a5.
- `spawn_projectile_from_attacker`: Reads attack flags from bit 4 of offset 17 in a5 and a speed value at offset 42 in a3 to compute direction, sets the projectile's frame counter at offset 4, timer at offset 18 (value 11), and update routine pointer at offset 20 in a1.
- `spawn_projectile_with_direction`: Initializes a projectile object pointed to by a1 by clearing its frame counter at offset 4 and assigning a default update routine pointer at offset 20, then optionally reads a direction index from offset 42 of the source structure in a3 and adjusts the frame counter using a lookup table if a flag bit is set.
- `copy_sprite_render_parameters`: Copies fields from a source structure in a0 to a destination in a1, computes an animation index into a lookup table for two signed offsets stored at bytes 8 and 10 of the destination, and applies additional positional adjustments when a mode flag at offset 44 of another structure equals one.
- `check_flag_and_copy_word`: Tests bit 2 of a global flag at offset 17 in a5; if clear, returns immediately.
- `spawn_object_from_template`: Reads two signed bytes from a template table at an offset, stores them as word values into an output structure along with saved registers, applies a tripled adjustment from another structure when a type field equals one, increments a counter from the source object, copies the source pointer, and returns one.
- `frag_move_moveq_lea_tst_beq_adda_dbra_r`: Short code fragment that copies a1 to d0, then loads 49 into d1, then loads the address of the memory at an offset from a4 into a1, then tests the memory at an offset from a1, then branches if the last result was zero, then adds 28 to a1, then loops back while counting down d1, then loads 0 into d0, then returns.
- `initialize_projectile_entity`: Calls a routine with index zero to obtain a value stored at offset 24 of the entity structure in a1, then computes screen position by subtracting camera offsets from the source object's coordinates and adding sprite-table dimensions.
- `frag_bpl_move_bra`: Short code fragment that branches if the last result was not negative, then copies 65535 to the memory at an offset from a1, then jumps to another point in the code.
- `spawn_projectile_with_direction_2`: Initializes a new entity structure in a1 by setting its type flag at offset 8 to 1, reading a direction byte from a lookup table indexed by the value at offset 42 of the source entity in a0, and storing that direction (sign-extended) into offsets 16 and 4 of the new entity.
- `assign_projectile_target_and_aim`: Stores the Y-coordinate from offset 2 of the structure in a2 into a global variable, then searches backward through a linked list of entities for one whose screen-relative position falls within bounds (X within 320 pixels and Y within 224 pixels of the scroll origin) and whose flags at offset 26 pass a mask test.
- `update_projectile_direction_velocity`: Computes the facing direction (0-7) of a projectile by comparing horizontal and vertical displacement against thresholds, adjusts the current direction toward the target by at most one step per frame using 16-direction wrapping arithmetic, then updates position from velocity components clamped to plus/minus 14 for vertical and plus/minus 10 for horizontal movement.
- `frag_addq_bra`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `frag_cmp_bgt_addq_bra`: Short code fragment that compares d7 with 65528, then branches if the comparison was greater, then adds 1 to d6, then jumps to another point in the code.
- `update_projectile_velocity_direction`: Decrements a counter at d6, wraps it modulo 16 into a signed direction value (negated for values above 8), stores that direction and sign flag into fields at offsets 16 and 8 of the structure in a2, then looks up horizontal and vertical velocity components from two tables indexed by the direction.
- `frag_cmp_ble_moveq_move_bpl_neg_lsr_bra`: Short code fragment that compares d4 with 14, then branches if the comparison was less or equal, then loads 14 into d4, then copies d4 to the memory at an offset from a2, then branches if the last result was not negative, then negates d4, then shifts d4 right by 1, then negates d4, then jumps to another point in the code.
- `clamp_vertical_offset`: Halves a 16-bit value in d4 and adds it to the word at offset 2 of the structure in a2, then clamps the signed byte at offset 14 of that structure (after adding the sign-corrected high word of d2 and the sign-extended byte at offset 14) to the range -10 to +10.
- `frag_cmp_ble_moveq_move_bpl_neg_lsr_bra_2`: Short code fragment that compares d2 with 10, then branches if the comparison was less or equal, then loads 10 into d2, then copies d2 to the memory at an offset from a2, then branches if the last result was not negative, then negates d2, then shifts d2 right by 1, then negates d2, then jumps to another point in the code.
- `process_sprite_collision_and_damage`: Processes sprite movement by updating coordinates, calculating clipping offsets, and iterating through a table of 74 objects to detect overlaps.
- `invoke_object_cleanup_handler`: Sets byte 36 of the structure in a0 to 255, calls another routine with the value from byte 37, then loads a parent pointer from a global variable.
- `frag_clr_movem_bra`: Short code fragment that clears the memory at an offset from a5, then restores saved registers from the stack, then jumps to another point in the code.
- `check_sprite_screen_bounds`: Checks whether the sprite coordinates at offsets 0 and 2 of the structure in a2 fall within screen bounds by subtracting global scroll values and comparing against thresholds of 320 and 224.
- `advance_command_stream_pointer`: Toggles a flag in d0 and selects one of two command stream buffers (source pointer and counter word) stored at negative offsets from a4 based on that flag.
- `read_command_entry`: Decrements a 16-bit counter at the address in a1, clearing it to zero when it reaches zero and advancing the source pointer in a0 by three bytes.
- `update_animation_frame_cycle`: Sets bits in a byte at the address in a2, XORs a byte from a0 with a bit-masked constant, stores the result into offset 8 of the structure in a3, and initializes fields at offsets 34 and 36.
- `initialize_object_entry_fields`: Loads a base address from a4 minus 29072 into a3, then iterates over 90 outer passes each containing 20 inner iterations.
- `process_object_proximity_attack_state`: Operates on the object in a3 by clearing bit 2 of the byte at offset 27, storing a code pointer at offset 8, and cycling a counter at offset 24 with wraparound at 3.
- `check_proximity_and_trigger_attack`: Computes the absolute difference between the horizontal coordinates at offset 20 of two objects; if within 16 pixels it sets a state value of 7, clears a pointer at offset 8, resets a frame counter at offset 24 to 7, calls an animation routine in a loop up to 9 times, and then attempts to spawn something.
- `frag_addq_cmpi_bls_clr_move_jsr_bra`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 3, then branches if the comparison was lower or same (unsigned), then clears the memory at an offset from a3, then copies 1 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_movea_moveq_jsr_move_add_clr_rts`: Short code fragment that copies a3 to a0, then loads 1 into d0, then calls another routine, then copies the memory at an offset from a3 to d0, then copies the memory at an offset from a3 to a0, then adds d0 to d0, then clears the memory at an offset from a5, then returns.
- `reset_state_and_set_handler`: Checks the 16-bit field at offset 24 of the structure in a3; if it equals 1, clears it to zero.
- `frag_bclr_jmp`: Short code fragment that clears bit 4 of the memory at an offset from a3, then jumps to another point in the code.
- `update_object_timer_and_state`: Calls a random-number routine with parameters 5 and 8, stores the 16-bit result at offset 38 of the structure in a3.
- `decrement_timer_and_check_condition`: Decrements a word counter at offset 24 of the structure in a3; if it goes negative the routine exits.
- `advance_timer_and_check_direction`: Increments the word counter at offset 24 of the structure in a3 and compares it against 7; if greater than 7 it branches forward.
- `decrement_timer_compare_threshold`: Decrements a word counter at offset 24 of the structure in a3 and compares it to 3; if less than or equal to 3 the routine exits.
- `cycle_random_pair_and_invoke`: Calls a random-number routine twice with different parameters (0/2 and 2/4), storing the two 16-bit results at offsets 24 and 38 of the structure in a3.
- `initialize_attack_and_scan_target`: Stores a function pointer at offset 8 of the structure in a3, clears bit 2 of a flag byte at offset 27, sets bits in the flags word at offset 26, and resets a frame counter at offset 24.
- `frag_tst_bne_clr_jsr_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then clears the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_addq_cmpi_bhi_move_jsr_bra`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 4, then branches if the comparison was higher (unsigned), then copies 2 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `run_countdown_and_finalize`: Clears a status word at offset 38 of the structure in a3, sets a countdown counter at offset 24 to 4 and a phase value at offset 40 to 6, then calls another routine each iteration.
- `frag_clr_jsr_bsr_tst_beq_bra`: Short code fragment that clears the memory at an offset from a3, then calls another routine (3 times in a row), then tests the memory at an offset from a3, then branches if the last result was zero, then calls another routine, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_bne_tst_bra`: Short code fragment that copies the memory at an offset from a3 to d0, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was not zero, then jumps to another point in the code.
- `check_target_reachability`: Computes a value by subtracting the word at offset 2 from the object pointed to by offset 16 in a3, adding the word at offset 10 of that same object, and adding 3.
- `frag_move_beq_movea_cmp_bls_ori_moveq_r`: Short code fragment that copies the memory at an offset from a3 to d0, then branches if the last result was zero, then copies d0 to a0, then compares d0 with the memory at an offset from a0, then branches if the comparison was lower or same (unsigned), then copies a3 to the memory at an offset from a4, then merges 1 into the memory at an offset from a3, then loads 1 into d0, then returns.
- `frag_clr_moveq_rts`: Short code fragment that clears the memory at an offset from a3, then loads 0 into d0, then returns.
- `frag_clr_moveq_rts_2`: Short code fragment that clears the memory at an offset from a3, then loads 0 into d0, then returns.
- `frag_clr_eori_move_jsr_bra`: Short code fragment that clears the memory at an offset from a3, then exclusive-ors 1 into the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `cycle_substate_and_update_field`: Loops indefinitely, incrementing a 16-bit counter at offset 24 of the structure in a3 and resetting it to zero when it exceeds 2.
- `frag_moveq_jsr_cmp_beq_move_bra`: Short code fragment that loads 0 into d1, then loads 3 into d2, then calls another routine, then compares d0 with the memory at an offset from a3, then branches if the last result was zero, then copies d0 to the memory at an offset from a3, then copies 1 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `cycle_state_and_call_subroutine`: Increments the 16-bit field at offset 24 of the structure in a3, wrapping it to zero when it exceeds 3.
- `frag_tst_beq_clr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then clears the memory at an offset from a5, then returns.
- `initialize_object_with_random_direction`: Sets a word at offset 34 to 99, stores a function pointer at offset 8, copies byte 36 to offset 38, and sets bits in the flags word at offset 26.
- `frag_clr_jmp`: Short code fragment that clears the memory at an offset from a4, then jumps to another point in the code.
- `update_object_movement_and_attack`: Updates an object's animation frame counter at offset 24, advances its position at offset 20 by one or two units depending on a direction flag at bit 0 of offset 25, and swaps facing fields at offsets 38 and 44 when the position exceeds a threshold.
- `update_object_facing_and_attack`: Swaps two 16-bit fields at offsets 38 and 44 of the object structure in a3, then cycles an animation frame counter at offset 24 through a range starting at 8 up to 11.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a3 to d0, then copies the memory at an offset from a3 to the memory at an offset from a3, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `set_flag_and_initialize_object_fields`: Sets bit 2 of the status word at offset 26 of the object in a3, stores constants 30 and 90 via a subroutine call into the word at offset 40, clears the counter at offset 24, then enters a loop that calls another routine twice per iteration while incrementing the counter until it exceeds 8.
- `clear_flag_and_run_timed_phases`: Clears bit 2 of the status word at offset 27 of the object in a3, sets a phase counter at offset 24 to 9 and calls an animation routine twice (for phases 9 and 10), then checks a condition via another call; if that check fails it loops back to clear the flag again.
- `process_fragment_state`: Processes a fragment structure in a3 by checking bit 5 of its flags at offset 27, optionally calling subroutines to set a timer and copy data, parsing command bytes from the stream pointer at offset 4, and updating movement direction based on position comparisons against a target.
- `frag_tst_bne_clr_move_add_lea_bra`: Short code fragment that tests d0, then branches if the last result was not zero, then clears the memory at an offset from a3, then copies the memory at an offset from a3 to d0, then adds d0 to d0 (2 times in a row), then loads the address of a location in the code into a1, then copies an indexed entry from a1 to the memory at an offset from a3, then jumps to another point in the code.
- `process_fragment_command`: Reads command bytes from a fragment's data stream, applies movement direction lookups from tables indexed by command value, and updates velocity components at offsets 22 and 34 of the fragment structure in a3.
- `frag_move_sub_bpl_cmp_bgt_moveq_bra`: Short code fragment that copies the memory at an offset from a3 to d1, then subtracts the memory at an offset from a1 from d1, then branches if the last result was not negative, then compares d1 with 65521, then branches if the comparison was greater, then loads 5 into d0, then jumps to another point in the code.
- `frag_cmp_bls_moveq_bra`: Short code fragment that compares d1 with 10, then branches if the comparison was lower or same (unsigned), then loads 1 into d0, then jumps to another point in the code.
- `frag_moveq_cmpi_bne_clr_bra`: Short code fragment that loads 7 into d0, then compares the memory at an offset from a3 with 11, then branches if the last result was not zero, then clears the memory at an offset from a3 (2 times in a row), then jumps to another point in the code.
- `process_fragment_movement_command`: Processes a movement command for a fragment structure in a3 by reading a direction index, looking up velocity components from a table at offset 34, optionally scaling them via bit 1 of offset 26, and loading animation data into offset 30.
- `update_fragment_direction_and_animation`: Computes a direction index (1, 5, or 7) for the fragment structure in a3 by comparing its X coordinate at offset 20 and Y coordinate at offset 22 against a target object's coordinates from a global pointer, then stores the new direction at offset 42 and loads a corresponding animation frame pointer from a lookup table into offset 30.
- `frag_movea_addq_move_subq_jsr_bra`: Short code fragment that copies the memory at an offset from a3 to a1, then adds 4 to a1, then copies the memory at a1 to the memory at an offset from a3, then subtracts 4 from a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then jumps to another point in the code.
- `frag_bclr_tst_bne_movea_addq_move_subq`: Short code fragment that clears bit 6 of the memory at an offset from a3, then tests the memory at an offset from a3, then branches if the last result was not zero, then copies the memory at an offset from a3 to a1, then adds 2 to a1, then copies the memory at a1 to the memory at an offset from a3, then subtracts 2 from a1, then jumps to another point in the code.
- `frag_tst_bne_movea_move_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then copies the memory at an offset from a3 to a1, then copies the memory at a1 to the memory at an offset from a3, then jumps to another point in the code.
- `process_fragment_command_byte`: Reads a 16-bit signed command word from the fragment data stream pointed to by offset 30 of the structure in a3, storing it at offset 24.
- `frag_btst_bne_tst_beq_ori_bra`: Short code fragment that tests bit 5 of the memory at an offset from a3, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was zero, then merges 512 into the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_jsr_btst_bne_bra`: Short code fragment that copies 10 to the memory at an offset from a3, then calls another routine, then tests bit 0 of the memory at an offset from a3, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_fragment_data_and_set_flags`: Copies 23 words (46 bytes) of fragment data from a source address computed by adding an offset stored at a global variable to a base pointer, into the structure pointed to by a3.
- `frag_tst_bne_movea_moveq_jsr_bra`: Short code fragment that tests d0, then branches if the last result was not zero, then copies a3 to a0, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `init_fragment_with_velocity`: Sets bit 2 (value 4) in the flags word at offset 26 of the fragment structure pointed to by a3, stores a pointer from a table into the first field, sets a type or state field at offset 38 to 3, and decomposes the packed velocity in d0 into x and y components stored at offsets 44 and 42 respectively, each adjusted by subtracting one quarter of itself.
- `update_fragment_position_and_tick`: Loops while a 16-bit counter at offset 38 of the fragment structure in a3 is non-negative: each iteration calls a routine with d1=0 and d2=30, stores the returned word at offset 24, adds words from offsets 42 and 44 to the position fields at offsets 20 and 22 respectively, calls another routine, and decrements the counter.
- `copy_fragment_data_and_reset`: Copies 23 words (46 bytes) of data from a global table into the fragment structure pointed to by a3, starting at offset 0, using an offset computed from two global variables.
- `frag_addq_cmpi_bhi_jsr_bra`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 3, then branches if the comparison was higher (unsigned), then calls another routine, then jumps to another point in the code.
- `frag_subq_bmi_jsr_bra`: Short code fragment that subtracts 1 from the memory at an offset from a3, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `advance_sprite_animation_frame`: Checks a global state variable relative to a4 for the value 3 and if so sets bit 0 of a flags word at offset 26 in the structure pointed to by a3.
- `frag_subq_bpl_move_jsr_bra`: Short code fragment that subtracts 1 from the memory at an offset from a3, then branches if the last result was not negative, then copies 1 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `advance_frame_lookup_animation_table`: Increments the 16-bit frame counter at offset 24 of the object in a3, and if it is still at most 11, loads a byte from a lookup table indexed by that counter into the word at offset 42.
- `decrement_frame_and_lookup_animation`: Decrements the 16-bit frame counter at offset 24 of the object in a3, then looks up a byte from a table indexed by that counter and stores it as a word at offset 42.
- `frag_addq_cmpi_bls_move_jsr_bra`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 4, then branches if the comparison was lower or same (unsigned), then copies 1 to the memory at an offset from a3, then copies 10 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_addq_cmpi_bls_move_jsr_bra_2`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 9, then branches if the comparison was lower or same (unsigned), then copies 7 to the memory at an offset from a3, then copies the memory at an offset from a3 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_addq_cmpi_bls_move_jsr_bra_3`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 13, then branches if the comparison was lower or same (unsigned), then copies 11 to the memory at an offset from a3, then copies 5 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_addq_cmpi_bls_move_jsr_bra_4`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 21, then branches if the comparison was lower or same (unsigned), then copies 17 to the memory at an offset from a3, then copies 15 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_addq_cmpi_bls_clr_move_jsr_bra_2`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 3, then branches if the comparison was lower or same (unsigned), then clears the memory at an offset from a3, then copies 10 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_move_jsr_bra`: Short code fragment that copies 4 to the memory at an offset from a3, then copies 20 to the memory at an offset from a3, then calls another routine, then copies 5 to the memory at an offset from a3, then copies 20 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_addq_cmpi_bhi_move_jsr_bra_2`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 9, then branches if the comparison was higher (unsigned), then copies 14 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `sequence_state_values_with_calls`: Sets the word at offset 24 in a3 to 8 and the word at offset 40 to 10, then calls another routine.
- `frag_addq_cmpi_bls_move_jsr_bra_5`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 15, then branches if the comparison was lower or same (unsigned), then copies 13 to the memory at an offset from a3 (2 times in a row), then calls another routine, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_clr_rts_2`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was zero, then clears the memory at an offset from a5, then returns.
- `frag_move_bra_4`: Short code fragment that copies 8 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_ori_clr_moveq_jsr_bne_bra`: Short code fragment that merges 4 into the memory at an offset from a3, then clears the memory at an offset from a3, then loads 1 into d1, then calls another routine, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bclr_addq_cmpi_bhi_move_jsr_bra`: Short code fragment that clears bit 2 of the memory at an offset from a3, then adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 12, then branches if the comparison was higher (unsigned), then copies 1 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `initialize_frame_sequence_and_spawn`: Sets the frame counter at offset 24 to 13, calls a subroutine, increments the counter, then calls another routine with the object in a0 and zero in d0.
- `frag_addq_cmpi_bls_clr_move_jsr_bra_3`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 2, then branches if the comparison was lower or same (unsigned), then clears the memory at an offset from a3, then copies 1 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `frag_addq_cmpi_bls_clr_move_jsr_bra_4`: Short code fragment that adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 4, then branches if the comparison was lower or same (unsigned), then clears the memory at an offset from a3, then copies 5 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `update_object_position_and_sprite`: Initializes object fields at offsets 34, 8, 44, 30, 32 and 38 in a3 from sprite data, then if the byte at offset 36 exceeds 4, computes a smoothed target position from two global pointers and adjusts the signed word at offset 20 toward it by one step per frame using the counter at offset 24 (wrapping at 2).
- `compare_halved_offset_to_counter`: Adds the signed word at offset 44 of the object in a3 to d1, shifts d1 right by one bit (logical), and compares the result with the word at offset 20.
- `advance_frame_and_update_sub_object`: Increments both the 16-bit counters at offsets 20 and 24 of the object in a3, resetting offset 24 to zero when it exceeds 2.
- `initialize_object_from_sprite_data`: Stores a routine address into offset 0 of the structure in a3, then reads a pointer from offset 12 of that structure, indexes it by four times the word at offset 24 (shifted left twice), and stores the resulting pointer at offset 42.
- `render_object_with_line_of_sight`: Loops over a count stored at offset 30 of the structure in a3, computing screen-space deltas for each iteration by calling a projection routine twice per pass and then drawing via another routine.
- `frag_move_ori_clr_rts`: Short code fragment that copies d0 to the memory at an offset from a3, then merges 8 into the memory at an offset from a3, then clears the memory at a3, then returns.
- `frag_clr_jsr`: Short code fragment that clears the memory at an offset from a5, then calls another routine.
- `initialize_object_and_clamp_velocity`: Initializes an object structure in a3 by setting velocity fields, clearing flags, storing a handler pointer at offset 8, and calling a routine to compute a value stored at offset 30.
- `clamp_velocity_and_adjust_direction`: Compares d0 against 6; if d0 is greater than 6 it subtracts 6 from the word at offset 20 of the object in a3 and clears the word at offset 24.
- `advance_projectile_frame_and_spawn`: Clamps an animation frame counter at offset 32 of the object structure in a3 to a maximum of 6, negating the direction byte at offset 32 when clamped, then stores the current frame index into offset 33 and looks up a sprite data value from a local table indexed by that frame, writing it to offset 42.
- `frag_moveq_jsr_move_addq_cmpi_beq_bsr_b`: Short code fragment that loads 0 into d1, then loads 4 into d2, then calls another routine, then copies d0 to the memory at an offset from a3, then adds 1 to the memory at an offset from a3, then compares the memory at an offset from a3 with 5, then branches if the last result was zero, then copies 1 to the memory at an offset from a3, then calls another routine, then jumps to another point in the code.
- `decrement_timer_and_respawn_sprite`: Decrements a word at offset 24 in the structure pointed to by a3, generates a pseudo-random value via a helper call with d1=0 and d2=3, stores the result at offset 38, then decrements offset 24 again.
- `cycle_sprite_animation_index`: Generates a pseudo-random value with d1=0 and d2=3, stores it at offset 42 in the structure pointed to by a3, copies that value to offset 24, calls another routine, then increments the word at offset 42.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `update_countdown_cutscene_state`: Decrements a 16-bit countdown timer at offset -31736 from a4 each call; while it is positive, checks a game-state variable and a level counter against thresholds before calling a pseudo-random routine to decide whether to reset the timer to -1.
- `compute_pseudo_random_offset`: Reads a 16-bit global variable relative to a4, adds the constant 37448, rotates right by 3 bits, and writes the result back.
- `compare_value_against_threshold_2`: Reads a 16-bit global variable relative to a4, adds the constant 37448, rotates right by 3 bits, and stores the result back.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `update_sprite_slot_positions`: Loops 34 times over a table of 12-byte entries starting at an offset from a4, copying each entry's fields into a working area relative to a4.
- `find_free_sprite_slot_and_set_position`: Scans a table of 34 twelve-byte entries relative to a4 for one whose active flag at offset 2 is zero.
- `update_fragment_positions_and_collisions`: Loops over 30 entries of 28-byte structures starting at offset -28174 from a4, decrementing each entry's timer field and advancing its position fields by velocity values when the timer expires or wraps past 20.
- `spawn_projectile_from_object`: Scans up to 30 entries of a global array (stride 28 bytes, base at offset -28174 from a4) for an inactive slot, then initializes it from the object in a0: computes screen position by halving the object's offsets and adding camera coordinates, or by using a linked data table when one is present.
- `blit_sprite_strip_to_bitmaps`: Computes horizontal and vertical clipping offsets for a sprite entry (looked up via an index from the caller's structure) against a 320-pixel-wide, 224-pixel-tall viewport, then programs Amiga blitter registers to copy four consecutive 16-byte-wide sprite strips from chip memory into four separate bitmap planes.
- `blit_bitmapped_region`: Computes the overlapping region between two bitmapped source structures, adjusts blitter pointer paths and modulo values for 16-pixel-wide blocks, then programs the Amiga hardware blitter registers directly to copy the region.
- `copy_bitmapped_block_via_blt`: Waits for the blitter, owns it, then programs two consecutive blit operations using parameters from a caller-supplied structure containing width, height, and source/destination addresses.
- `blit_tile_map_rows`: Waits for and owns the blitter, then sets DMACON to 33856 to enable DMA channels.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares the memory at an offset from a4 with 5, then branches if the last result was zero, then returns.
- `frag_tst_bne_clr_bra`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then clears the memory at an offset from a4, then jumps to another point in the code.
- `set_blt_source_dest_pointers`: Increments a global word counter and wraps it to one when it exceeds ten, then uses the counter as an index into a table of four-byte entries to load a source pointer from offset twenty of the selected entry.
- `lookup_tile_byte_from_map`: Computes a byte offset into a tile map by shifting d1 right by 4 and multiplying by a global stride value, then adding the result of shifting d0 right by 4 plus 1.
- `read_joystick_direction_counters`: Clears four word-sized counters in global variables, then reads JOY0DAT and tests individual direction bits (bit 1 for right, bit 9 for left) to increment or decrement two separate movement counters.
- `format_score_and_render`: Converts a 16-bit value in d2 into four ASCII digit characters stored in a scratch buffer at a negative offset from a4, then tail-calls another routine with d2 set to 2 and the formatted digits available for display.
- `frag_lea_clr_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then clears the memory at a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then clears the memory at a0, then calls another routine, then returns.
- `add_bcd_delta_to_counter`: Adds BCD delta values from four global bytes (at offsets -31700 through -31697 from a4) to a 4-byte BCD counter pointed to by a0, using repeated abcd instructions across two or three passes depending on the sign of the counter's masked value and a flag.
- `unpack_nibbles_and_blit_tiles`: Reads three bytes from the source buffer in a0, unpacking each byte into two nibble-bytes (high nibble first, then low nibble) written to a global scratch buffer at offset -31684 from a base pointer.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `blit_tile_to_planes`: Loops over a count of cells, reading one tile-index byte per iteration from a source buffer in a0, computing an offset into a 24-byte-per-tile graphics table via index times 24, and writing the eight bytes from that table entry into three separate planar bitmaps (pointers loaded from offsets 12, 8, and 28 of the structure in a1) at positions spaced by the screen stride stored at offset 0 of that structure.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmp_beq_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then compares d0 with the memory at an offset from a4, then branches if the last result was zero, then returns.
- `display_disk_prompt_and_wait`: Clears a 16-bit flag, calls two subroutines three times, copies 16 longwords from a global table into a destination pointer, then sets a state variable at offset -31662 to 4.
- `run_difficulty_selection_screen`: Displays a difficulty selection screen with cycling text options (Easy, Normal, Hard, Flame) using graphics library calls, reads joystick input to cycle through four difficulty choices stored in a global variable, and upon confirmation sets corresponding game-mode flags and a selected-difficulty value before returning.
- `render_hud_overlay`: Sets up a sprite entry structure at offset -28220 from a4 with position derived from two global coordinates, then conditionally queues sprite strips via a blit routine for two entities (at offsets -31812 and -31808) based on their type indices, also rendering additional sprites with fixed positions and sizes.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `render_hit_flash_and_effects`: Draws a base sprite strip via blit_sprite_strip_to_bitmaps, then if a global counter at offset -31040 is nonzero, decrements a flash timer and conditionally draws additional effect sprites with varying frame indices.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `setup_sprite_strip_entries`: Selects between two sprite data tables (8 or 6 entries) based on whether d0 is zero, then loops that many times computing horizontal and vertical screen positions by adding global offsets to values from the selected table, storing each result into a structure at negative offsets from a4, and calling a blit routine for each entry while incrementing an entry counter in the structure.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `draw_scoreboard_panel`: Draws a scoreboard panel onto a RastPort, selecting different starting positions and pen colors depending on whether the input argument is zero or nonzero.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_run_two_player_match`: Validates two player name strings by comparing each character against a digit threshold, setting a bitmask for valid entries, then runs a match loop where both players' values are adjusted via a helper routine until one reaches a target sum of 5 or 10 depending on whether one or both players are active, and finally calls display routines to render the results.
- `increment_name_character_with_clamp`: Reads a character code from a table at a0 indexed by d2, adds a global offset word, clamps the result between decimal 33 and 90 (wrapping below 33 to 65), and stores it back; optionally advances to the next table slot (up to index 4) initializing it to 65 when a second global flag is set.
- `format_digit_string_with_blanks`: Calls a setup routine, writes eight ASCII zero characters into two adjacent longwords in the global data area, then loops over 9 rows of 6 columns comparing each source character against a threshold derived from a space marker.
- `load_credits_animation`: Loads the credits.ani animation file via a helper that builds a path from a four-character prefix and the filename, stores the resulting pointer in a global slot at offset -28968 from a4, then enters a state machine (driven by a 16-bit state variable at offset -31662) that plays through two timed phases with frame-advance calls and waits for each phase to complete before transitioning to the next state.
- `run_intermission_screen_sequence`: Sets a state variable to 3, loads an animation file, initializes display buffers and copper lists, then enters a loop drawing intermission screens with text and graphics for a countdown before transitioning to the next game state.
- `initialize_gameplay_sequence`: Waits for the game state at offset -31662 from a4 to be zero, sets it to 3, performs cleanup and resource initialization, then loads three animated files (highscore.ani, lose2.ani, lose3.ani) into global pointers.
- `initialize_game_state`: Checks a state word at offset -31662 from a4; if zero, clears and sets several state fields, calls three cleanup routines on pointers loaded from offsets -26588, -26634, and -26534, then calls additional setup routines.
- `reset_sprite_entries_wait_vbi`: Stores 16 into a global word at offset -32578 from a4, clears the adjacent word, then zeroes three consecutive words (offsets 20, 22, 24) of a structure at offset -26546 from a4 and calls another routine.
- `initialize_game_state_2`: Calls initialization subroutines, loads an animated file by name, copies 16 longwords into a color map table, sets a game state counter to 4, initializes sprite position and wave counters (50 waves, 17 sprites per wave with random positions scaled by 95 and 106), then enters the main gameplay loop that decrements wave and sprite counters and resets sprite positions when they exceed bounds.
- `spawn_and_position_sprites`: Loops over sprite slots, calling a random-number routine to compute positions via multiplication by 95 and 106, stores them at offsets 20 and 22 of the structure in a3, increments a counter at offset 24 wrapping from 16 back to 9, then calls blit_sprite_strip_to_bitmaps.
- `load_title_screen_and_wait`: Loads the title animation file, initializes display buffers and copper lists, sets up sprite palettes, then enters a polling loop that waits for user input or a timeout before transitioning to the next game state.
- `initialize_game_state_3`: Sets a global state variable to 1, initializes display buffers and copper lists, loads an animation file named 'win.ani', and sets up initial game parameters including joystick input and sprite positions.
- `check_joystick_direction_state`: Calls a joystick-reading routine twice, checking a global direction counter at offset -31666 from a4 after each call.
- `update_animation_frame_state`: Manages animation frame timing by decrementing global counters and shifting word-sized data between source and destination buffers.
- `initialize_bitblit_registers`: Waits for the blitter to be idle by polling bit 6 of DMACONR, then sets BLTAFWM and BLTALWM to -1, clears BLTAMOD, BLTDMOD, BLTADAT, and BLTAPTH, writes 33792 to DMACON, and sets BLTCON0 to 496.
- `decrement_counter_trigger_action`: Decrements a 16-bit global counter at offset -31056 from a4 and returns if still positive.
- `frag_move_beq_clr_moveq_movea_jsr_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then branches if the last result was zero, then clears the memory at an offset from a4, then loads 60 into d0, then copies the memory at an offset from a4 to a6, then calls another routine, then copies the memory at an offset from a4 to a0, then calls another routine, then clears the memory at an offset from a4, then returns.
- `store_value_and_call_handler`: Reads a pointer from a global variable accessed through a4 and returns if it is zero.
- `frag_moveq_movea_jsr_rts`: Short code fragment that loads 120 into d0, then copies the memory at an offset from a4 to a6, then calls another routine, then returns.
- `load_title_music_track`: Checks whether the current music state at offset -31048 from a4 equals 1 and returns if so.
- `frag_moveq_jsr_rts`: Short code fragment that loads 4 into d0, then calls another routine (2 times in a row), then returns.
- `check_level_type_and_switch_vectors`: Compares a global word at offset -32570 from a4 against 3 and clears another global word at offset -31048 if equal, then compares the same field against 6 and clears that word again if equal; if the cleared word equals 2 it loads 2 into d0 and calls another routine to switch an interrupt vector set, then branches to a shared code path.
- `load_gameplay_music_track`: Stops the current track, loads module data with index 2, then checks a level-type field at offset -32570 from a4; if it equals 3 or 6 the routine returns without loading.
- `load_interlude_music_track`: Checks whether the current music state at offset -31048 from a4 equals 3 and returns if so.
- `load_alternate_title_music`: Checks whether the current music state at offset -31048 from a4 equals 4 and returns if so.
- `load_alternate_interlude_music`: Checks whether the current music state at offset -31048 from a4 equals 5 and returns if so.
- `allocate_chip_relocatable_memory`: Allocates 17000 bytes of chip memory (type 2) via AllocMem, stores the pointer in a global variable, then walks a table of 22-byte entries adding the allocation base address to each entry's offset field until a negative value terminates the loop.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_jsr_movea_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_movea_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_movea_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_jsr_movea_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `init_audio_dma_channels`: Calls a sub-routine to allocate memory, stores the result pointer, installs four callback function pointers at offsets 24 through 36 of that structure, then configures five Amiga audio DMA channels by setting their control registers (AUD0LCH through AUD3LCH) with period values and lengths, enabling them via DMACON and INTENA writes.
- `switch_interrupt_vector_set`: Compares the requested vector slot in d0 against a cached value at offset -31054 from a4, returning immediately if they match.
- `restore_interrupt_vectors_and_dma`: Calls another routine if a pointer at offset -31052 from a4 is nonzero, then clears that pointer and writes 780 to INTENA and F to DMACON. It then installs up to four interrupt handler vectors (slots 7 through 10) via exec.SetIntVector using pointers stored in global variables, skipping any that are null.
- `disable_dma_channels_in_table`: Loops three times over a table of 18-byte entries starting at offset -26718 from a4.
- `compute_sprite_blitter_offset`: Checks a global flag and returns if zero; otherwise reads a 16-byte entry from a table indexed by d0, extracts width (halved), height, and other fields into d2, d3, and d4, computes an x-offset in d1 (defaulting to -120 for negative indices), then calls another routine with these parameters.
- `scan_table_for_nonzero_entry`: Loops 8 times over a table starting at offset -31882 from a4, testing each longword for zero.
- `tiny_clr_rts`: Small routine of 2 instructions that clears -(a0), then returns.
- `allocate_blitter_from_pool`: Checks a global flag and returns if zero.
- `handle_blit_countdown_completion`: Manages a countdown at offset 6 of the structure in a1.
- `process_command_response_codes`: Compares a byte at offset 4 of the structure in a0 against two values.
- `read_input_update_frame_counter`: Reads two bytes from offsets 18 and 20 of the chip memory at base address a fixed address (joystick port registers) into a global buffer, writes the constant value 65281 to offset 52 of that same hardware structure, increments a word counter in the global buffer, then decrements a second word counter and when it reaches zero resets it and increments a long-word frame counter.
- `handle_copper_sprite_interrupt`: Copper interrupt handler that disables DMA, sets the sprite position pointer table address, triggers POTGO polling, copies a long from a global variable to the blitter control register, and writes two bytes from hardware registers into global variables.
- `copy_bytes_with_run_length`: Copies bytes from a source in a0 to a destination in a1 using a run-length encoding scheme.
- `dispatch_compressed_data_block`: Checks whether the first byte at a0 equals 4; if not, stores six bytes from a0 into global variables at offsets -31013 through -31009 relative to a4, then branches based on the value stored at offset -31014 by calling one of several subroutines.
- `decode_arithmetic_coded_stream`: Decodes an arithmetic-coded bitstream by maintaining a 32-bit value register shifted against a probability mask, comparing the top bits to a threshold of 256 to decide each binary outcome.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d5, then loads 0 into d4, then loads 9 into d6, then copies 511 to d2, then returns.
- `emit_character_or_string_token`: If the value in d0 exceeds 255 it treats it as a string reference: subtracts 257, uses the result as an index into a table at a6 to fetch a packed offset and length, then copies that many bytes from a source pointed to by a5 into a1.
- `frag_subq_move_dbra_rts`: Short code fragment that subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `decode_and_copy_bitplane_data`: Reads a control byte from a0 and a width limit from a global variable.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `append_path_components`: Builds a path string in a buffer at offset 670 of the structure in a6.
- `frag_movem_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a0 to d1, then copies d0 to d2, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_movem_move_movea_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies d0 to d1, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_movem_move_movea_jsr_rts_3`: Short code fragment that saves registers on the stack, then copies d1 to d3, then copies d0 to d1, then copies a0 to d2, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `resolve_and_build_path_entries`: Iterates up to 64 entries at offset 74 of the structure in a6, matching each against a filename using a string-comparison routine, then attempts to open or load a resource identified by the constant 1005 via two helper calls.
- `frag_movem_lea_moveq_clr_bsr_addq_dbra`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a6 into a0, then loads 63 into d7, then clears the memory at an offset from a0, then calls another routine, then adds 6 to a0, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `decrement_and_clear_counter`: Decrements a short counter stored at an offset from a pointer and, if the counter reaches zero or was already invalid, clears the counter and, when a flag at the base of the structure is non-zero, calls another routine and invokes a function pointer stored in a table.
- `search_table_for_match`: Walks a table of entries using a fixed stride and compares an input value with a field in each entry, calling another routine when a match is found.
- `parse_smus_module_file`: Parses a SMUS-format module file loaded into memory, reading FORM/SMUS chunk headers and iterating over SHDR, INS1, TRAK, and SNX sub-chunks to extract tempo, volume table indices, channel count, instrument data, sample pointers, pattern length, and track event sequences into a structure in a5.
- `frag_moveq_clr_bsr_move_rts`: Short code fragment that loads 4 into d0, then clears the stack, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_moveq_clr_bsr_move_rts_2`: Short code fragment that loads 2 into d0, then clears the stack, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_moveq_clr_bsr_move_rts_3`: Short code fragment that loads 1 into d0, then clears the stack, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of the memory at an offset from a7 into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_movem_move_bsr_cmp_bne_rts`: Short code fragment that saves registers on the stack, then copies d0 to d1, then copies the memory at an offset from a6 to d0, then calls another routine, then compares d0 with d1, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_movem_move_beq_movea_bsr_bra_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to a0, then calls another routine, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `remove_object_from_table`: If an object pointer is valid, clears a status flag in a global structure and iterates over a 64-byte name field, calling another routine for each non-empty byte.
- `frag_movem_clr_bset_tst_bne_moveq_bsr_r`: Short code fragment that saves registers on the stack, then clears the memory at an offset from a6, then sets bit 0 of the memory at an offset from a6, then tests d0, then branches if the last result was not zero, then loads 1 into d0, then clears d1, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_struct_to_message`: Calls another routine and, if certain conditions on the returned values and a pointer are met, copies a small fixed-size block from memory into a structure, updates several fields, and clears a byte in that structure.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (clr.l, bclr.b) and then falls through into the code that follows, with no return of its own.
- `clear_flag_and_iterate_table`: Checks a flag in a global variable, clears it, and then iterates through a table of integers, calling another routine for each non-zero entry until a counter reaches four.
- `clear_and_process_four_tables`: The routine clears four entries of a global table and then, for each entry, copies a short from a pointer table into the table and walks a short list subtracting values from a counter, storing overflow and flag bytes.
- `copy_struct_fields_and_update_table`: Copies seven words from one area of a structure to another area of the same structure and then copies a word from one offset to another.
- `execute_callback_and_helpers`: Saves registers, copies the structure pointer from a1 into a6, and checks a function pointer at offset 44 of that structure; if nonzero it calls through the pointer.
- `update_timer_and_process_slots`: Decrements a 16-bit counter at offset 50 of the structure in a6 and, when it reaches zero, reads a word from a table indexed by half the value at offset 2, stores the high byte as a divisor at offset 56 and the quotient at offset 54, then computes a CIA timer value by multiplying that quotient by 11932 and writing the result to the CIAA TAHI/TALO registers with control register set to 17.
- `frag_movem_move_beq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies the memory at an offset from a6 to a1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then returns.
- `process_sound_table`: Iterates a table of four entries starting at offset 466 in the structure pointed to by a6, invoking callbacks stored in each entry and setting bits in a mask based on their return values, then writes the resulting mask to AUD0LCH.
- `frag_clr_bset_move_asl_lea_rts`: Short code fragment that clears d0, then sets bit d7 of d0, then copies d0 to a fixed memory address, then copies d7 to d0, then shifts d0 left by 4, then loads the address of a fixed memory address into a0, then copies 2 to an indexed entry from a0, then returns.
- `allocate_slot_from_pool`: Searches a table of four 22-byte entries starting at offset 466 in the structure pointed to by a6 for an inactive slot matching a type byte, optionally checking a secondary condition at offset 58 when a word at offset 10 is nonzero.
- `frag_move_clr_moveq_bsr_dbra_rts`: Short code fragment that copies d0 to the stack, then clears the memory at an offset from a6 (2 times in a row), then loads 3 into d0, then calls another routine, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `clear_flag_byte`: Computes an address from a global variable and a register value, writes zero to a byte at that address, and if the following byte equals one, writes two to the first byte.
- `frag_move_clr_moveq_bsr_dbra_rts_2`: Short code fragment that copies d0 to the stack, then clears the memory at an offset from a6 (2 times in a row), then loads 3 into d0, then calls another routine, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `clear_slot_and_notify`: Computes a byte offset from an input value and a base pointer, clears a byte at that slot, and if the following byte is non-zero, marks the slot, calls a callback via an indirection, and clears the next byte and the slot byte.
- `compute_scroll_speed_parameters`: Clears a word at offset 464 in the structure pointed to by a6, then if d0 is nonzero computes an absolute difference between two values scaled left by 8 bits and divides it by d0 to produce a speed quotient stored as a packed long at offset 462 with a remainder term at offset 460.
- `advance_scroll_position_by_step`: Reads a step count from offset 464 and a multiplier from offset 54 in the structure pointed to by a6, computes a signed displacement, and adds it to a position value at offset 460.
- `clear_active_slot_after_callback`: Saves d1 and a0, indexes a word table at offset 60 from a6 by the byte in d0 times four, and if that word is nonzero calls a routine then clears it.
- `copy_slot_word_from_object_table`: Saves d0 and a0, sign-extends the byte in d0, scales it by four, and copies a word from offset 34 of the object pointer at a6+6 into the slot table at a6+60.
- `frag_addi_bra`: Short code fragment that adds 122 to d4, then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `allocate_and_validate_block`: Saves registers, preserves d0 as the input pointer in d3, and allocates 474 bytes via a memory allocation routine with flags in d1 set to 65537.
- `decrement_counter_and_branch`: Calls another routine, checks the returned pointer is nonzero, reads a short from offset 32642 in the pointed-to block, decrements it and writes it back.
- `update_reference_counters`: Walks a table of pointers, compares a 31-word block from each entry with a reference block, updates reference counters in a structure, and copies data through a fixed-point scaling loop into a global variable.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `search_and_link_object_entry`: Saves registers, allocates a 100-byte block (96 bytes plus header), then copies 96 bytes from the input object into it.
- `decrement_counter_and_call_twice`: Reads a pointer from offset 68 of the object in a0, checks it is nonzero, then loads a short from offset 30 in that structure, decrements it and writes it back.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a2 (2 times in a row), then returns.
- `frag_cmpi_blt_clr_rts`: Short code fragment that compares d7 with 4, then branches if the comparison was less, then clears d0, then returns.
- `process_sprite_state_dispatch`: Reads a state byte from the structure pointed to by a1, dispatches on its value (0, 1, 2, or 3), and for state 1 computes a scaled dimension using a lookup table multiplied by 54728 then shifted right by 15, storing it at offset 6 of an entry in the array at a6+1188 indexed by d7 times 10.
- `compute_scaled_dimensions_and_store`: Compares a byte value in d2 against a field at offset 50 of the structure in a3.
- `frag_cmpi_bne_clr_bra`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra`: Short code fragment that compares d0 with 3, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `compute_scaled_values`: Performs arithmetic operations using values from global variables and structure fields to calculate scaled results, stores the results in a structure at offsets 18 and 20, and returns negative one if a value at offset 10 is two.
- `init_audio_cia_timers`: Allocates memory for two structures, creates an execution signal, opens the audio.device and ciaa.resource, then configures CIA-A timer A with a reload value of 10240 (high byte 46, low byte 156) and sets the Control Register A to start continuous timed mode.
- `frag_movem_move_beq_bsr_rts`: Short code fragment that saves registers on the stack, then copies a6 to d0, then branches if the last result was zero, then calls another routine (4 times in a row), then restores saved registers from the stack, then returns.
- `close_device_and_release_resources`: Checks that a base pointer is nonzero and that a device handle at offset 1000 is valid.
- `execute_signal_sequence`: Calls a sequence of three different functions from a global table, passing an argument to one, and returns a value formed by masking an input register with the result of a table call.
- `store_task_and_flags`: Clears a word in a structure pointed to by a register and, if a flag in another register is non-zero, stores a value into the structure, calls a routine via a global function pointer, stores the result, and copies the flag into the structure.
- `compare_strings_case_insensitive`: Compares two byte strings character by character, converting lowercase letters to uppercase before comparison, and advances both pointers until a mismatch or a zero terminator is found.
- `frag_move_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies a0 to d0, then copies the top of the stack to a0, then returns.
- `allocate_memory_block_with_header`: Adds 4 bytes to the size in d0 and allocates that amount via exec.AllocMem after checking available memory with exec.AvailMem, or calls a custom allocator if one is set in a global function pointer.
- `free_memory_block_with_header`: If the pointer in a0 is nonzero, subtracts 4 to reach the block header, reads the stored size from that header, and calls exec.FreeMem to release the allocation.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies a0 to d0, then copies the top of the stack to a0, then returns.
- `check_and_branch_on_result`: Calls another routine and tests its return value; if non-zero, it calls several other routines in sequence, conditionally invoking another routine based on a pointer and a bitmask check, before returning a 64-bit value.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.

### datafont

- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.

### objects1

- `add_byte_with_carry_bcd`: Adds the byte at offset minus one from the pointer in a0 to the byte at offset minus one from the pointer in a1, including the extend flag in the sum, then applies BCD adjustment to the result.

### objects2

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### objects3

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### objects4

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### objects5

- `frag_ori`: Short code fragment that merges 8 into d0, then merges 66 into d0, then merges 1 into d0, then merges 0 into d0 (4 times in a row).

### objects6

- `xor_word_and_subtract_byte`: Subtracts the value of the extend flag plus the byte at offset minus two from a0 from that same byte, then XORs a 16-bit register value into the word pointed to by a6.

### objects7

- `frag_ori_2`: Short code fragment that merges 8 into d0, then merges 202 into d0, then merges 1 into d0, then merges 0 into d0 (4 times in a row).

### objects8

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `check_value_and_clear_bit`: Checks whether d4 holds a valid unsigned word value using chk, then clears bit d4 of the byte at the address in a4 and sets bits 1 and 5 of the byte at offset 1 from a2.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_device_and_register_entry`: Opens a device through a library call, allocates a message port, clears 32 bytes of a buffer at a fixed offset from a base pointer, and registers the buffer pointer and a size value into a table indexed by scanning for a null terminator in an array of pointers.
- `frag_cmp_bls_movea_jsr_rts`: Short code fragment that compares d1 with 8, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a4 to a6, then calls another routine, then copies the memory at an offset from a4 to a6, then returns.
- `copy_bytes_from_source_to_dest`: Decrements d1 by 1 and uses it as an index into two tables at offsets -32626 and -32654 from a4, subtracting d3 from the size entry and adjusting if negative.
- `frag_move_lsr_subq_movea_dbra_rts_2`: Short code fragment that copies d3 to d0, then copies d3 to d1, then shifts d1 right by 1, then subtracts 1 from d1, then copies d2 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_move_lsr_subq_movea_dbra_rts_3`: Short code fragment that copies d3 to d0, then copies d3 to d1, then shifts d1 right by 2, then subtracts 1 from d1, then copies d2 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_cmp_bls_movea_jsr_rts_2`: Short code fragment that compares d1 with 8, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a4 to a6, then calls another routine, then copies the memory at an offset from a4 to a6, then returns.
- `frag_subq_bmi_add_lea_clr_moveq_rts`: Short code fragment that subtracts 1 from d1, then branches if the last result was negative, then adds d1 to d1 (2 times in a row), then loads the address of the memory at an offset from a4 into a0, then clears an indexed entry from a0, then loads 1 into d0, then returns.
- `return_constant_8`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_cmp_bls_movea_jsr_rts_3`: Short code fragment that compares d1 with 8, then branches if the comparison was lower or same (unsigned), then copies the memory at an offset from a4 to a6, then calls another routine, then copies the memory at an offset from a4 to a6, then returns.
- `add_value_to_table_entry`: If d3 is nonzero it returns immediately.
- `return_constant_9`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_10`: Returns the constant an address in d0 to the caller without any other effect.
- `lookup_and_compare_chip_memory`: Calls another routine to get an index, decrements it by one and exits if negative.
- `return_constant_11`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_subq_bmi_add_lea_move_rts`: Short code fragment that subtracts 1 from d1, then branches if the last result was negative, then adds d1 to d1 (2 times in a row), then loads the address of the memory at an offset from a4 into a0, then copies an indexed entry from a0 to d0, then returns.
- `return_constant_12`: Returns the constant an address in d0 to the caller without any other effect.
- `copy_bytes_from_table_entry_2`: Decrements a word counter in d1 and branches away if negative, otherwise doubles it twice for longword indexing into a table relative to a4.
- `copy_words_loop_from_d3`: Moves a0 to d0 and tests bit 1; if set it branches away.
- `frag_move_lsr_subq_movea_dbra_rts_4`: Short code fragment that copies d3 to d0, then copies d3 to d1, then shifts d1 right by 2, then subtracts 1 from d1, then copies d2 to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `return_constant_13`: Returns the constant an address in d0 to the caller without any other effect.
- `empty_stub_26`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_bne_cmp_move_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then compares d0 with 37, then branches if the last result was not zero, then copies 8 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then copies 8 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then returns.
- `frag_cmp_bne_move_rts`: Short code fragment that compares d0 with 35, then branches if the last result was not zero, then copies 2 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then copies 2 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then returns.
- `frag_cmp_bne_move_rts_2`: Short code fragment that compares d0 with 33, then branches if the last result was not zero, then copies 4 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then copies 4 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then returns.
- `frag_cmp_bne_move_rts_3`: Short code fragment that compares d0 with 20, then branches if the last result was not zero, then copies 16 to the memory at an offset from a4, then copies 99 to the memory at an offset from a4, then copies 16 to the memory at an offset from a4, then copies 99 to the memory at an offset from a4, then returns.
- `frag_cmp_bne_move_rts_4`: Short code fragment that compares d0 with 36, then branches if the last result was not zero, then copies 64 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then copies 64 to the memory at an offset from a4, then copies 50 to the memory at an offset from a4, then returns.
- `frag_cmp_bne_not_rts`: Short code fragment that compares d0 with 17, then branches if the last result was not zero, then inverts the memory at an offset from a4, then returns.
- `frag_cmp_bne_movea_eori_rts`: Short code fragment that compares d0 with 89, then branches if the last result was not zero, then copies the memory at an offset from a4 to a0, then exclusive-ors 512 into the memory at an offset from a0, then returns.
- `frag_cmp_bmi_bhi_sub_move_rts`: Short code fragment that compares d0 with 80, then branches if the last result was negative, then compares d0 with 87, then branches if the comparison was higher (unsigned), then subtracts 80 from d0, then copies d0 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then returns.
- `frag_cmp_bne_lea_addq_rts`: Short code fragment that compares d0 with 88, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a0, then adds 1 to the memory at an offset from a0, then loads the address of the memory at an offset from a4 into a0, then adds 1 to the memory at an offset from a0, then returns.
- `empty_stub_27`: Empty routine: returns to the caller immediately without doing anything.
- `scan_list_for_size_match`: Loads a pointer from a global variable, adds four to it, and reads a word value from another global.
- `frag_subq_bra_2`: Short code fragment that subtracts 8 from a0, then jumps to another point in the code.
- `clear_counter_and_wait_flag`: Saves registers d2, d3, and a2 on the stack, then clears a 16-bit word at a global variable offset from a4.
- `send_io_request_and_close_device_2`: Checks whether a longword at offset 18 of a structure at offset -28694 from a4 is nonzero; if so it sets a command word to decimal 10 in an IO request block, stores the structure pointer into the request, calls exec.DoIO to submit it, then calls exec.CloseDevice to close the device.
- `install_joystick_interrupt_server`: Initializes an interrupt node at offset negative 28672 from a4 by setting type to 2, priority to 9, clearing the flags field, storing a4 as the node's data pointer, and loading a handler address from a table.
- `frag_bra_move_rts`: Short code fragment that jumps to another point in the code, then copies 49152 to a fixed memory address, then returns.
- `frag_move_beq_clr_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then branches if the last result was zero, then copies 16384 to a fixed memory address, then copies d0 to a fixed memory address, then copies 49152 to a fixed memory address, then clears the memory at an offset from a4, then returns.
- `remove_joystick_interrupt_server`: Checks whether a global flag at offset negative 28658 from a4 is nonzero; if so, calls exec.RemIntServer for interrupt 5 using the node at offset negative 28672 from a4, then clears that flag to zero.
- `frag_bra_lea_moveq_jsr_move_beq_rts`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `init_dual_view_graphics`: Initializes two 320x224 five-plane bitmaps from a single chip memory allocation, sets up view structures with copper lists for each, allocates and clears a 16-entry color map, then enables DMA by writing to DMACON.
- `build_copper_list_and_copy_words`: Calls graphics.MakeVPort and graphics.MrgCop twice on two different view structures stored in global variables relative to a4, saving the resulting copper lists into separate globals.
- `free_chip_memory_block`: Checks that the pointer in a0 is nonzero and that the field at offset 8 of the structure it points to is also nonzero.
- `frag_move_beq_adda_bsr_movea_moveq_jsr_2`: Short code fragment that copies a0 to d0, then branches if the last result was zero, then copies a0 to the stack, then adds 12 to a0, then calls another routine, then copies the top of the stack to a1, then loads 44 into d0, then calls another routine, then returns.
- `iterate_and_free_table_entries`: Loops over 25 entries indexed by d2 (doubled twice for longword addressing) in a table relative to a4.
- `frag_move_movea_jsr_movem_jmp`: Short code fragment that copies d7 to d1, then copies the memory at an offset from a4 to a6, then calls shutdown_game_and_free_resources, then restores saved registers from the stack, then jumps to another point in the code.
- `free_linked_list_of_memory_blocks`: Looks up a pointer from a table indexed by d0 (doubled twice for longword indexing) relative to a4.
- `free_linked_pointer_tree`: Walks a tree of pointers starting at a0, counting nodes until a null terminator is found, then frees the entire pointer block via a memory-free routine.
- `shutdown_game_and_free_resources`: Frees color maps, copper lists, view port copper lists, and memory blocks associated with the game's graphics setup, closes open library handles via CloseLibrary and FreeMem, removes a joystick interrupt server if active, sends an I/O request to close a device, and iterates over a table of 25 entries to free them before returning.
- `free_memory_blocks_and_cleanup`: Checks two global pointers relative to a4 and frees each non-null block via exec.FreeMem, clearing the pointer afterward.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at an offset from a3, then calls another routine.
- `setup_blt_and_copy_rows`: Calls two routines through offsets in a library pointer loaded from a global, then writes 33856 to DMACON.
- `frag_movea_bsr_jsr_rts`: Short code fragment that copies the top of the stack to a4, then calls another routine, then copies the memory at an offset from a4 to a6, then calls another routine (2 times in a row), then returns.
- `blit_rows_with_dma_trigger`: Loops an outer count from d2 times, and inside loops 20 times reading a byte from the buffer in a0, computing a combined offset by shifting it left seven and five bits and adding the results, forming an address relative to a2, then calling a routine through a library jump table.
- `empty_stub_28`: Empty routine: returns to the caller immediately without doing anything.
- `update_blt_source_destination`: Increments a 16-bit global counter and resets it to one if it exceeds ten.
- `lookup_byte_from_grid_table`: Computes a row offset by shifting d1 right four bits and multiplying by a global stride value, then shifts d0 right four and adds one to form a column index.
- `read_joystick_and_mouse_input`: Clears four 16-bit counters in global variables relative to a4, then reads JOY0DAT from custom chip register a fixed address (shifted right by 16 if the port flag in d0 indicates port 2).
- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `render_score_and_blit_sprites`: Converts a 16-bit unsigned value in d2 into four BCD digits stored in a 4-byte buffer at offset -31671 from a4, then compares the first byte to ASCII zero and skips two bytes if not equal.
- `frag_lea_clr_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then clears the memory at a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then clears the memory at a0, then calls another routine, then returns.
- `unpack_nibbles_to_buffer`: Loops three times, reading a byte from the source in a0 and splitting it into two nibbles: the high nibble is stored at consecutive bytes in a buffer at offset -31684 from a4, then the low nibble is stored at the next byte.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `blit_sprite_rows_to_planes`: Loops over a count of rows, computing an offset as row index times sprite width plus a column value, then reads one byte from a 24-byte-per-entry tile table indexed by a lookup byte from a source buffer in a0.
- `empty_stub_15`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_cmp_beq_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then compares d0 with the memory at an offset from a4, then branches if the last result was zero, then returns.
- `empty_stub_16`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_move_jmp`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a4 to d2, then jumps to another point in the code.
- `frag_jsr_move_movem_rts`: Short code fragment that calls another routine, then copies d4 to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `empty_stub_17`: Empty routine: returns to the caller immediately without doing anything.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_sub_movea_jsr_movem_rts`: Short code fragment that subtracts the memory at a2 (advancing a2) from d5, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_sub_movea_jsr_movem_rts_2`: Short code fragment that subtracts the memory at a2 (advancing a2) from d5, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_sub_movea_jsr_movem_rts_3`: Short code fragment that subtracts the memory at a2 (advancing a2) from d5, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_sub_movea_jsr_movem_rts_4`: Short code fragment that subtracts the memory at a2 (advancing a2) from d5, then copies the memory at an offset from a4 to a6, then calls another routine, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_18`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_19`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_20`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_21`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_22`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_23`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_24`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_25`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
