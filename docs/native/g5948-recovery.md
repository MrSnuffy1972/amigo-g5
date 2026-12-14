# Game 5948 (Amazed (1991)(ECP)(AU)[v Byte Bandit]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05948). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 57 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 14 of 14 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 153 of 153 named (0 author symbols), 153 of 153 described (69 by rule, 64 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 257 of 257 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 198296 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5843 of 5845 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 348638 |
| code | 22254 |
| data | 273054 |
| padding | 17046 |
| unused | 240128 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 733 | 24 |
| IffLoaderV2.0 | 3 | 218 | 5 |
| execute | 2 | 117 | 2 |
| Music | 2 | 498 | 18 |
| cd | 2 | 282 | 5 |
| Wait | 2 | 117 | 2 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:nomem | 2 | 33 | 1 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:copy | 2 | 576 | 37 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:cd | 2 | 282 | 5 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:LOADER | 2 | 465 | 43 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:bootblock | 1 | 218 | 10 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:sound1 (raw code file, load address unknown) | 1 | 0 | 0 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:CHAR (raw code file, load address unknown) | 1 | 0 | 0 |
| Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:SPACE (raw code file, load address unknown) | 1 | 2306 | 1 |

## Cases handled

- Amazed (1991)(ECP)(AU)[v Byte Bandit]/Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:Trashcan/LOADER: truncated hunk executable (hunk 0 runs past the end of the file), not loadable: data
- Amazed (1991)(ECP)(AU)[v Byte Bandit]/Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:sound1: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Amazed (1991)(ECP)(AU)[v Byte Bandit]/Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:CHAR: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Amazed (1991)(ECP)(AU)[v Byte Bandit]/Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:SPACE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 branch displacement
- 2 never-loaded region(s), 163840 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_object_from_tile_data_2`: Reads tile type bytes from lookup tables indexed by an object's ID, stores them at offsets 20 and 36 of the object structure, computes adjacent indices, and copies a byte sequence into a buffer using a loop bounded by a count stored in the object.
- `initialize_object_from_tile_data`: Reads a tile type byte from a lookup table indexed by the object's ID, stores it at offset 20 and computes an adjacent index stored at offset 24 of the structure in a1.
- `copy_row_to_tile_buffer`: Computes a tile type value by adding 11 and 1 to the long at offset 12 of the structure in a1, stores it at offset 16, sets a row counter from the long at offset 20 minus 1 into offset 80, then loops from index 0 copying bytes from the source buffer in a0 (offset by the long at offset 24) into a tile data area indexed through offset 84 of the structure.
- `initialize_map_tile_and_spawn`: Initializes a tile entry by writing a type value of 10 into a map array indexed by two offsets from the structure in a1, copies properties from a source tile index to a destination tile index within the same array, and conditionally increments a counter on the source tile.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `query_object_and_store_result`: Stores the value at offset 64 of the structure in a1 into offset 108, then sets up parameters (offsets 48, 52, constant 320, and a pointer from offset 1136 of another structure shifted right by 2) and calls a dispatch routine selected by value 92.
- `initialize_object_and_clear_grid`: Stores a value from offset 28 of the structure in a1 into a grid cell indexed by the sum of offsets 36 and 40, then calls two dispatch routines with parameters at offset 92.
- `reset_object_state_and_clear_timers`: Clears fields at offsets 128 and 132 of the structure in a1, loads four values from offsets 92 through 104 into d1–d4, then calls a dispatch routine via a5 with command 92.
- `initialize_linked_list_node_2`: Allocates two nodes via dispatch calls (operation codes 24 and 28) and stores them at offsets 12 and 16 of the structure in a1, then copies values from arrays indexed by d1 into offsets 4 and 8.
- `initialize_linked_list_node`: Allocates a node via a dispatch call with operation code 48, stores the result at offset 24 of the structure in a1, and sets bit 0 of the flags word at offset 32.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `frag_tst_bne_lea_move_lsr_bra`: Short code fragment that tests d3, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `load_successor_pointer_from_table`: Reads the long at offset 8 of the structure in a1, shifts it left by 2, and loads the long at offset 24 of the table indexed by that value into offset 12 of the structure.
- `frag_move_lsl_tst_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 1000 to d1, then jumps to another point in the code.
- `frag_move_lsl_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `copy_fragment_data_between_buffers`: Copies multiple fields from a source structure in a1 into indexed slots of the buffer in a0 (including offsets 8, 20, 48, 52, and 56), stores a constant 10 at offset 20 of the destination slot, zeroes a byte in a sub-buffer, then runs two byte-copy loops that transfer data from source-indexed regions to destination-indexed regions using counts read from the buffer.
- `copy_bytes_between_buffers`: Reads the byte at offset 16 of the structure in a1 (shifted left by 2) from the buffer in a0 and stores it as a count at offset 28, then clears the counter at offset 32.
- `indirect_jump_stub_3`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `frag_clr_moveq_add_lsr_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 4 into d2, then adds a1 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `unlink_node_from_list`: Calls a dispatch routine with operation code 24 to obtain a new index, stores it at offset 12 of the structure in a1, and clears the table slot at that index.

### IffLoaderV2.0

- `load_iff_ilbm_file`: Opens dos.library and intuition.library, opens a file in mode 1005 (read), reads and validates an IFF ILBM header, then iterates over BMHD, CAMG, and BODY chunks.
- `close_libraries_and_screens`: Waits in a loop while bit 6 of the CIAA_PRA byte is set, then closes the window and screen whose global pointers are nonzero via their respective library base offsets, and closes two library bases stored in global variables.
- `frag_tst_beq_movea_move_jsr_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a6, then copies a fixed memory address to d0, then copies a fixed memory address to a1, then calls another routine, then clears a fixed memory address, then returns.
- `frag_movea_move_jsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies 108 to a1, then copies 1 to d0, then copies 15 to d1, then copies 0 to d2, then copies 0 to d3, then copies a fixed memory address to a6, then calls another routine, then returns.
- `frag_move_movea_jsr_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d1, then copies a0 to d2, then copies a fixed memory address to a6, then calls another routine, then compares d3 with d0, then branches if the last result was not zero, then returns.

### execute

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found via a field indexed by each entry's count.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Music

- `wait_for_port_message`: Finds the current task, returns zero immediately if a field at a fixed offset in that task is non-zero, otherwise opens a library into a global variable, waits on the task's message port, stores the received message in a global variable, calls a routine through a function pointer read from the library base, then forbids multitasking and replies to the stored message.
- `open_music_libraries_and_init`: Opens graphics.library, iff.library, and intuition.library (with version 14), storing each library pointer into consecutive global variables.
- `initialize_audio_and_timers`: Stores a fixed value into a global variable, then calls another routine and adds its result together with a constant to fill fourteen consecutive longword slots in a global table with a running sum.
- `convert_word_to_hex_digits`: Takes the word in d0 and writes four ASCII hex digit characters to consecutive bytes of a global variable buffer, starting from the most significant nibble, rotating the value left by four bits after each digit.
- `find_max_byte_in_buffer`: Scans a fixed run of bytes in a global variable buffer, keeping the largest byte value in a word register, and then returns that maximum plus one multiplied by 1024 in the upper word of d0.
- `frag_move_lea_rts`: Short code fragment that copies 129 to a fixed memory address (2 times in a row), then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to a fixed memory address (2 times in a row), then returns.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `frag_lea_moveq_movea_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 14 into d7, then copies the memory at a0 (advancing a0) to a1, then clears the memory at a1, then loops back while counting down d7, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65535 to a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then clears a fixed memory address (3 times in a row), then returns.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
- `increment_frame_and_update_channels`: Saves all registers, increments a global word counter and compares it with 6; when equal it clears the counter to zero and calls another routine before restoring registers and returning.
- `execute_track_event_command`: Reads a command nibble from offset 2 of the event structure in a6 and dispatches accordingly: commands 0 and 8 reset or set up a tracking state with speed and direction offsets looked up from a global table, command 1 jumps through a vector table at a global address, command 2 adjusts a position value by a signed amount from offset 3 of the event structure, and commands 3 and 4 set or clear bit 1 of CIAA_PRA.
- `frag_lsl_clr_move_lea_cmp_beq_addq_bra`: Short code fragment that shifts d0 left by 1, then clears d1, then copies the memory at an offset from a6 to d1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `copy_word_offset_sixteen_to_six`: Copies the word at offset 16 of the structure in a6 into the word at offset 6 of the structure in a5, then returns.
- `sets_audio_dma_and_copies_channel`: Clears a global word, calls another routine once for each of four channels, then writes the accumulated value OR'd with bit 15 to the DMA control register.
- `unpack_channel_state_per_frame`: Clears two words of the structure in a6, copies a long word from the table indexed by d1 when a flag is set, and when the first word is not -3 unpacks the high nibble of the byte at offset 2 into a table-selected channel record, updating words at offsets 4 through 18 and the volume word through a per-mode adjustment clamped to 0 to 64.

### cd

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a global pointer at offset 356, tracking the maximum value found in a field at offset 4 of each node.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_entity_rendering_properties`: Toggles a bit in the byte pointed to by a3, then computes and stores encoded pointers at offsets 208, 212, and 444 of the entity structure in a1 using constants 216 and 448.
- `configures_entity_rendering_properties`: Calls a dispatch routine through a5 with command code 736 to set entity properties including position from offset 580 of a4 and color zero.
- `initialize_entity_rendering`: Calls a dispatch routine repeatedly with command code 736 to configure entity properties including position, sprite data pointer, color, and visibility.

### Wait

- `find_max_and_prepare_buffer_4`: Walks a linked list of entries starting from a table at offset 356 of the base structure, comparing each entry's field at index stored in word one against an initial maximum of 149 to find the largest value.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:nomem

- `idle_wait_and_reply`: Finds the current task via FindTask with a null name, and if the flag at offset 2 of its structure is zero, waits on its message port and retrieves any pending message.

### Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:copy

- `find_max_and_prepare_buffer_5`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found (initialized to 149) by comparing field values indexed through each node's count.
- `frag_move_bra_5`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_moveq_move_bra`: Short code fragment that loads 1 into d1, then copies d1 to the memory at an offset from a1, then copies the memory at an offset from a4 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_add_lsl_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a4 to d1, then adds the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then jumps to the address in a6.
- `store_indexed_byte_and_branch`: Increments a counter at offset 4 of the structure in a1, compares it with a value at offset 8, and branches forward if greater or equal.
- `toggle_bit_compare_set_sentinel`: Toggles bit 3 of a byte at offset 8224 from a2, pops a longword from the stack into d0, then compares the value at offset -116 from a4 with the value at offset -120 from a4.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then shifts d1 left by 2, then adds the memory at an offset from a4 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a4, then jumps to the address in a6.
- `toggle_bit_and_dispatch_conditionally`: Toggles bit 3 of a byte at offset 25976 from a6, loads d2 with successive constants (105 then 101), compares the value at offset -176 from a4 against 39, and if equal calls a routine through a5 twice with d0 set to 12 and a4 adjusted by -56 each time.
- `toggle_flag_and_dispatch_command`: Toggles bit 3 of a byte at offset 105 from a0 using d7 as an index, branching forward if the result is negative.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to another point in the code.
- `frag_moveq_lea_jsr_move_bra`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to another point in the code.
- `call_handler_and_conditionally_store`: Saves the longword at (a1) into d1, calls a routine through a5 with d0 set to 20 and a4 offset by 148, then restores d1 back to (a1).
- `dispatches_on_command_code_value`: Reads a long word at offset 4 of the structure in a1 and compares it against constants -1, 35, 40, 41, and 124, branching to different handlers for each match.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `initializes_entity_and_sets_type_fields`: Clears the long word at offset 4 of the structure in a1, calls a routine through a5 with command code 20 and a4 offset by -148 to retrieve a value stored at offset 8.
- `store_byte_via_scaled_index`: Reads the value at offset -364 from a4, shifts it left by 2, adds the pointer stored at (a1) to form an index into the buffer in a0.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a4 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `swap_bytes_through_buffer_loop`: Loops by computing an index from the value at offset -504 from a4 shifted left by 2 plus the pointer at (a1), reads a byte from that buffer position in a0 into d2, stores it at offset 8 of the structure in a1, then recomputes the same index and writes the byte at offset 7 of the structure back to that buffer position.
- `frag_nop_bchg_bgt_move_tst_bne_bra`: Short code fragment that pauses for one no-operation step, then flips bit d3 of the memory at an offset from a2, then branches if the comparison was greater, then copies the memory just below a0 (moving a0 down) to d0, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `follow_chain_until_zero_byte`: Loops by computing an index from the value at offset -560 from a4 shifted left by 2 plus the pointer at (a1), reads a byte from that buffer position in a0 into d2, and stores it into (a1).
- `allocate_node_or_link_existing`: Calls a dispatch routine with operation code 16 to allocate a slot, storing the result at offset 4 of the structure in a1.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.
- `store_value_and_check_sentinel`: Calls a dispatch routine with operation code 20, then stores the returned value into a table indexed by the field at offset 4 of the structure in a1.
- `initialize_object_chip_buffers`: Allocates chip memory buffers for an object structure in a1 by dispatching through a5 with operation codes 24, 28, and 32 to fill offsets 12, 16, and 20 respectively, then clears several fields including offsets 24, 28, 440, 444, 452, and 456, stores a longword count at offset 32, and sets offset 448 to negative one.
- `allocate_chip_buffers_for_object_3`: Allocates chip memory buffers of type 472 via dispatch calls through a5 for fields at offsets 8, 4, and 748 of the structure in a1, using base pointers loaded from offsets 244, 204, and 292 of a2.
- `allocate_chip_buffers_for_object_2`: Allocates three chip memory buffers of type 472 via a dispatch call through a5: one for an object at offset 248 in a2, one sized from the value at offset 4 of the structure in a1 placed at offset 240 in a2, and a third using a pointer derived from offset 776 of a4 shifted right by 2.
- `allocate_chip_buffers_for_object`: Allocates three chip memory buffers of type 472 via a dispatch call through a5: one for an object at offset 248 in a2, one sized from the value at offset 32 of the structure in a1 shifted left by 2 (with size 400) for the buffer at offset 160 in a2, and conditionally one of zero size for the buffer at offset 40 in a2.
- `frag_moveq_move_movea_jsr_tst_beq_bra`: Short code fragment that loads 1 into d1, then copies 472 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was zero, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `allocate_block_and_store_result`: Doubles the value at offset 32 of the structure in a1, then calls a dispatch routine with operation code 472 using that doubled value as size and the original offset-32 value as an index, storing the returned result into offset 28.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `dispatch_fragment_operations`: Calls a routine through a5 with operation code 472 and various parameters loaded from offsets 8, 12, 16, 20, and 24 of the structure in a1, selecting different base addresses from a2 at offsets 204, 244, 248, 252, and 256; then conditionally stores a shifted address value at offset 472 of the structure and clears bits at offset 440 based on flags at offsets 452 and 440.
- `frag_lea_move_lsr_movea_jsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies d1 to d2, then copies the memory at an offset from a1 to d1, then copies 472 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `update_bitmask_flags_conditionally`: Tests the long at offset 440 of the structure in a1; if nonzero it calls a dispatch routine with operation code 472 using an address from offset 832 of a4 shifted right by 2.

### Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:cd

- `find_max_and_prepare_buffer_6`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found (initialized to 149) via each entry's count field and indexed data.
- `frag_move_bra_6`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `configure_entity_rendering_properties`: Toggles a bit at a3, computes pointer-derived values stored into offsets 4, 208, 212, and 444 of the entity structure in a1, then calls the dispatch routine through a5 with command code 736 multiple times to configure rendering properties including position from offset 580 of a4 and color zero.
- `configure_entity_rendering`: Configures entity properties including position, sprite data pointer, and color by repeatedly calling a dispatch routine with command code 736.
- `reset_object_state_and_reinitialize`: Reads a value from offset 608 of the structure in a2 and calls a routine through a5 with command 736; if that value is zero, it resets a global counter at offset 440 to zero, reads an index from the object in a1, looks up data via a table indexed by that value, and issues several more routine calls through a5 with command 736 using different destination pointers (offsets 296, 416, 40, 336) and parameters.

### Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:LOADER

- `loads_program_and_jumps_to_entry`: Saves the stack pointer, opens the exec library, allocates memory, and loads resource files by calling several subroutines.
- `frag_tst_beq_jsr_movea_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then loads 0 into d0, then copies a fixed memory address to a7, then returns.
- `combines_bitplane_rows_into_buffer`: Loops over a block of 16-bit words starting at a fixed source address, ORs five source rows together and inverts the result into one destination row, and copies the source rows to five further destination rows at fixed offsets.
- `call_super_state`: Wrapper that calls the exec library function SuperState and returns its result to the caller.
- `call_user_state`: Wrapper that calls the exec library function UserState and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move_beq_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `lock_and_examine_disk_directory`: Calls a helper routine with a string address to resolve a device path, then calls dos.Lock on the resulting path with access mode exclusive (negative value -2) to obtain a lock.
- `lists_directory_entries_until_done`: Repeatedly calls the DOS directory-scan call on a directory handle, and for each entry found calls two other routines; when the scan returns zero it reads the DOS error code, then closes the handle.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies a1 to d1, then copies d0 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `writes_null_terminated_string`: Counts the bytes of the null-terminated string at the address in d0 by scanning forward one byte at a time, then passes the string and that count to the DOS write call on the standard output handle.
- `frag_move_bsr`: Short code fragment that copies 10 to d0, then calls another routine, then copies 13 to d0.
- `frag_movem_move_lea_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies d0 to the memory at a1, then copies a1 to d2, then copies 1 to d3, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a fixed memory address to d1, then copies 500 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `read_string_from_input_stream`: Reads bytes one at a time in a loop by calling two subroutines, storing each byte into a global buffer starting at offset 1036 and advancing the pointer.
- `frag_clr_suba_move_movem_rts`: Short code fragment that clears the memory at a2 (advancing a2), then subtracts 1036 from a2, then copies a2 to a fixed memory address, then restores saved registers from the stack, then returns.
- `writes_bytes_to_structure_and_decrements`: Compares a2 against 1036 and if equal branches away.
- `frag_move_lea_movea_jsr_clr_rts`: Short code fragment that copies 1 to d3, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies a1 to d2, then copies a fixed memory address to a6, then calls another routine, then clears d0, then copies a fixed memory address to d0, then returns.
- `frag_move_bsr_beq_rts`: Short code fragment that copies 1006 to d2, then calls another routine, then branches if the last result was zero, then copies an address to d2, then copies an address to d3, then calls another routine (2 times in a row), then returns.
- `load_all_game_resources`: Opens and loads twenty different resource files sequentially by their filenames, allocating memory for each one using specific source and destination addresses and sizes.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_3`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_4`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_5`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_6`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_7`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_8`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_9`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_10`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_11`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_12`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_13`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_14`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_15`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_16`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_17`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_18`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_19`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_20`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.

### Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:bootblock

- `patch_device_vector_table_entry`: Disables interrupts by clearing bit 15 in the custom chip interrupt-enable register and increments a nesting-depth byte at offset 294 of the ExecBase structure.
- `restore_interrupts_and_return_status`: Calls another routine twice, then invokes a library function at offset -96 from the structure in a6.
- `hook_device_vectors_with_interrupt_guard`: Disables interrupts by writing to the custom chip interrupt-enable register, increments a nesting-depth byte at offset 294 in the structure pointed to by a6, opens trackdisk.device and installs hook routines into the device's private vector table at offset negative 28 and into the Exec task structure at offset 148, saving the original vectors into global variables.
- `build_self_linked_node`: Builds a small node in the data area with a marker word and pointer fields that refer back to its own location, then calls a library function with it and stores the result.
- `update_disk_checksum_and_counter`: Reads CIAA_PRA and CIAB_PRB, disables interrupts by writing 16384 to INTENA, then copies a block of bytes from a source table into a destination buffer pointed to by offset 40 of the structure in a1.
- `check_guard_words_and_jump`: Checks two 16-bit global guard words for the value -1, increments a 32-bit global counter and compares it against 20999; if all conditions are met, calls another routine to verify serial data, then loads a function pointer from a global variable and jumps to it indirectly.
- `verify_serial_data_against_table`: Enables interrupts by writing bit 14 to the interrupt-enable register and resets DMA via the DMA control register, then increments a retry counter at offset 294 of the structure in a6.
- `enable_dma_and_interrupts`: Sets the DMA enable bit in the DMA control register, then, when the retry counter reaches zero, enables the master interrupt bits.
- `frag_lea_move_cmp_bcc_addi_movea_bsr_rt`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to d0, then compares d0 with 2, then branches if the carry flag is clear, then adds 1 to the memory at a0, then copies a fixed memory address to a6, then calls another routine, then returns.
- `frag_move_bra_7`: Short code fragment that copies 65535 to the memory at a0, then jumps to another point in the code.

### Amazed (1991)(ECP)(AU)[v Byte Bandit].adf:SPACE (raw code file, load address unknown)

- `initialize_chip_memory_and_jump`: Sets the stack pointer to address 7f800, clears several global variables, stores a vector at absolute address 6C in chip RAM, writes two values to the DMA control register, then calls another routine through an absolute address.
