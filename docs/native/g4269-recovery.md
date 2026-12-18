# Game 4269 (LittlePuffInDragonland v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04269). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1312810 top-level bytes in 40 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 78 raw-word lines |
| Functions named and described | pass, 150 of 150 named (0 author symbols), 150 of 150 described (62 by rule, 87 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1194 of 1194 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 47580 bytes, 70 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4805 of 4805 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 567078 |
| code | 6632 |
| data | 739037 |
| padding | 63 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 48 | 8 |
| PUFF | 1 | 101 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1425 | 35 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 91 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 50 | 26 |
| PUFF#unpacked | 1 | 3080 | 70 |

## Cases handled

- LittlePuffInDragonland_v1.0/LittlePuffInDragonland_v1.0.hdf: hard-disk image (AmigaDOS OFS, 1440 blocks): its filesystem parses and all 32 files in it are byte-identical to the extracted tree LittlePuffInDragonland_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1053 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk03): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- LittlePuffInDragonland_v1.0/LittlePuffInDragonland_v1.0_hdf/LittlePuffInDragonland/data/PUFF: crunched executable unpacked with ancient scan (Vice: Huffman compressor with RLE, 28672 -> 47580 bytes), 17 of 17 windows confirmed in reference RAM, loaded at $-396: recovered as u7
- LittlePuffInDragonland_v1.0/LittlePuffInDragonland_v1.0_hdf/LittlePuffInDragonland/data/PUFF: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware` (PUFF): Sets up hardware registers including CIAB_PRB, COLOR00, DMACON, and INTENA with specific bit patterns, configures stack pointer, and initializes memory locations at fixed addresses. Kind: disk hardware check. Pass path: CIAB_PRB read value matches expected hardware signature.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `setup_dma_structure`: Initializes a DMA structure at a fixed memory location by setting specific control words and storing a function pointer, then executes a routine through a jump table.
- `frag_jsr_move_pea_jmp`: Short code fragment that calls another routine, then copies 20085 to a fixed memory address, then copies an address to a fixed memory address, then copies 20217 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then jumps to another point in the code.
- `copy_and_jump`: Copies data from one memory location to another using a loop, updates specific hardware registers with fixed values, loads a pointer from the stack into a global variable, and jumps to a fixed address.
- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_move_addq_rts`: Short code fragment that copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (addq.w, not.w, ori.b) and then falls through into the code that follows, with no return of its own.

### PUFF

- `initialize_hardware`: Sets up hardware registers including CIAB_PRB, COLOR00, DMACON, and INTENA with specific bit patterns, configures stack pointer, and initializes memory locations at fixed addresses.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a fixed memory address into a3, then calls another routine, then jumps to another point in the code.
- `initialize_data_table`: Initializes a data table by copying 256 words from one memory location to another.
- `decode_table_entry`: Processes a table entry by shifting bits from a data pointer, accessing tables based on shifted values, and handling conditional branches based on sign flags of retrieved words before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_main_game_loop`: Clears a table of 16320 words by zeroing any value above 1012, doubles each of sixteen consecutive global words, then enters a repeating loop that calls display-copy and entity-update routines.
- `copy_display_buffer_rows`: Loops 127 times copying data from a source area to a destination area in chip memory, advancing both pointers by 40 bytes each iteration.
- `copy_block_to_destination`: Copies eleven 32-bit longwords (44 bytes total) from a source table at chip memory offset 27788 to a destination buffer at offset 29208 using post-increment addressing on both pointers.
- `clamp_and_update_sprite_position`: Clamps a sprite's vertical position to the range 34 through 116, adjusting its direction field when boundaries are hit, then writes a mirrored offset into a separate structure and sets a global flag based on whether the direction is negative.
- `update_two_matching_entities`: Loops twice over entity slots spaced 36 bytes apart starting at offset a fixed address, checking each slot's type field against a global value; for matching entities it clamps a vertical coordinate to the range 34 through 86 and calls another routine with the updated pointer.
- `advance_entity_state_machine`: Manages a multi-phase state machine: when active, it increments a frame counter up to eight ticks then resets and calls another routine; when inactive, it decrements a global timer and upon reaching zero checks two entity structures at offsets a fixed address and a fixed address for position bounds before activating the state.
- `run_multi_phase_entity_sequence`: Handles an active sequence by counting down five ticks with periodic vertical adjustments, then resets; when idle it scans a table of 128-byte-stride entities for type 65 matching a global ID, toggles an activity flag, and either increments a sub-state or activates the timed sequence with position data from the found entity.
- `cycle_entity_type_33_phases`: When a global state equals 33, scans up to 128 entity slots for type 80 with matching ID, sets an active flag, and cycles through five phases by incrementing a counter and adjusting offset 22 by 24 each step; on the final phase it decrements the counter back to zero, clears the flag, calls another routine, and stores the result plus 100 into the global state.
- `cycle_entity_type_1_phases`: When a global state equals 1, scans up to 128 entity slots for type 80 with matching ID, sets an active flag, and cycles through five phases by incrementing a counter and adjusting offset 22 by 24 each step; on the final phase it decrements the counter back to zero, clears the flag, calls another routine, and stores the result plus 100 into the global state.
- `conditionally_set_global_word_one`: Tests a global word for a positive value and checks that a word at offset 34 of the structure in a6 is zero, that a signed word at offset 0 of the structure is at most 80, and that a global byte is zero; if all conditions pass it stores 1 into a global word and returns, otherwise it falls through to store -1 into a different global word.
- `frag_subq_moveq_bsr_bne_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then loads 41 into d0, then calls another routine, then branches if the last result was not zero, then loads 43 into d0, then calls another routine, then branches if the last result was not zero, then copies 300 to a fixed memory address, then returns.
- `clear_entity_states_and_advance_counter`: Searches for two entities by ids 47 and 42 using the lookup routine, then clears the byte at offset 16 of both found entity structures.
- `advance_global_state_machine`: Reads a signed word at offset 16 of a global structure loaded into a1 from absolute address a fixed address and branches on its sign.
- `frag_moveq_bsr_bne_move_clr_rts`: Short code fragment that loads 48 into d0, then calls another routine, then branches if the last result was not zero, then copies d2 to d3, then loads 45 into d0, then calls another routine, then branches if the last result was not zero, then clears an indexed entry from a6, then copies 39 to an indexed entry from a0, then returns.
- `search_entity_table_by_id`: Loads the base of an entity table and checks up to three entries by reading index bytes from offsets 16, 17, and 18 of the structure in a6, multiplying each by 36 to form an offset into the table, and comparing the word at offset 6 of each candidate slot against d0; returns when a match is found or all three are exhausted.
- `increment_counter_on_position_match`: Checks that a global counter at offset 27786 is below 15, then verifies position and type fields of the structure in a6 against specific bounds (type 32, coordinates between 84-180 horizontally and 148-180 vertically); if those fail it checks a second entity at offset a fixed address with similar bounds before incrementing the global counter.
- `reset_sprite_word_for_active_entries`: Loops 64 times over a table of 18-byte entries starting at address a fixed address, checking each entry's word at offset 16 for value 1 and its signed word at offset 6 for less than 30; when both conditions hold it stores the value 128 into the word at offset 0 of that entry.
- `update_sprite_animation_frames`: Increments a global animation phase counter, then loops over 64 entries in a sprite table at offset 36 of each entry.
- `update_entity_scroll_positions`: Updates scroll or camera positions by adding velocity values from global state, clamping results to a maximum of 105, then iterates over nearby entities calling a lookup routine and checking trigger zone overlaps against bounding boxes derived from the current position, adjusting entity offsets based on direction flags stored at offsets in a table.
- `check_trigger_zone_overlap`: Checks whether a trigger zone at offset 0 or 36 of a table overlaps a bounding box derived from coordinates in a6, returning 1 for the first match, -1 for the second (when a global equals 32), or 0 otherwise.
- `copy_tile_data_to_chip_memory`: Clears a global word, calls another routine, then copies 199 rows of 48 words each from a source table at 27828 into chip RAM starting at a fixed address using the COLOR00 register as a write target; it increments a global counter and wraps it with a mask of 1, toggling between two banks, then decrements a frame counter and loops back while that counter is nonzero.
- `add_bcd_bytes_to_structure_fields`: Saves a6, points it at address a fixed address, clears the carry flag, then performs four successive abcd.b additions from consecutive bytes below a5 into the four bytes at offsets 0 through 3 of the structure in a6, restoring a6 before returning.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 55636, then branches if the last result was not zero, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_bsr_movea_move_clr_dbra_rts`: Short code fragment that calls another routine, then copies a fixed memory address to a0, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_clr_movem_jsr_rte`: Short code fragment that copies 16416 to a fixed memory address, then clears a fixed memory address, then saves registers on the stack, then copies several registers to or from memory (2 times in a row), then calls another routine, then restores saved registers from the stack, then copies 16416 to a fixed memory address, then copies 49184 to a fixed memory address, then returns from the exception.
- `initialize_display_and_enable_interrupts`: Writes 16416 to INTENA to disable interrupts, clears a global word, copies eight words from chip RAM addresses starting at 1292 into the bitplane pointer area at a fixed address through a fixed address, calls another routine, then conditionally calls one of two other routines based on whether the global word is zero, and finally writes 16416 to INTREQ and 49184 to INTENA to acknowledge interrupts and re-enable them.
- `frag_move_tst_bne_rts`: Short code fragment that copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_movea_dbra_rts`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_movea_dbra_rts_2`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `clear_entity_pool_load_definitions`: Clears 64 entity slots of 36 bytes each at a global array, writing sentinel value -1000 at offset 0 and an incrementing index at offset 18 in each slot.
- `initialize_entity_fields_by_type`: Compares the word at offset 6 of the structure in a4 against nine different constant values (16, 22, 25, 30, 33, 89, 65, 88, 80) and for each match sets specific words within the entity at offsets 4, 8, 14, 24, and 26 to type-dependent constants, or clears a global variable when the type is 80.
- `initialize_audio_channels_and_dma`: Performs a nested delay loop using dbra on d0 and d1, then writes the value 56022 to the AUD0LCH through AUD3LCH period registers, sets each channel's length register (AUD0LEN through AUD3LEN) to 1, sets each volume register (AUD0VOL through AUD3VOL) to 64, and writes 32783 to DMACON to enable audio DMA.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_lea_move_moveq_dbra_trap`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then loads 255 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then raises software trap 0.
- `frag_lea_jmp`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a fixed memory address into a3, then jumps to another point in the code.
- `copy_table_and_decode_bitflags`: Copies 256 longwords (1024 bytes) from the source table pointed to by a6 into a local buffer, then sets up pointers and counters for a bit-flag decoding loop that branches out to further processing.
- `traverse_bitflag_node_tree`: Walks a binary tree of 16-bit signed nodes indexed through tables at a5 and a6, using a bit-flag word read from a stream via a4 to decide which table to follow at each level; returns when it encounters a negative node value or exhausts the flag bits.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_jmp_2`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a fixed memory address into a3, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 6499 to d0, then jumps to another point in the code.
- `frag_move_lea_jmp`: Short code fragment that copies d0 to d0, then loads the address of a fixed memory address into a7, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### PUFF#unpacked

- `frag_btst_bne_nop_rts`: Short code fragment that tests bit 14 of a fixed memory address, then branches if the last result was not zero, then pauses for one no-operation step (5 times in a row), then tests bit 14 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_moveq_bsr_dbra_rts`: Short code fragment that loads 1 into d5, then loads 16 into d6, then loads 15 into d7, then calls another routine (2 times in a row), then loops back while counting down d7, then returns.
- `decompress_sprite_data_from_source_table`: Loops 20 times reading words from a source table at 1292 into a0 and writing results to a destination at 29248; for each iteration it extracts nibbles from the current word and compares them against stored values, adding deltas from d5 or d6 when they differ, then packs the updated bytes back into a word and stores it at the destination.
- `frag_jsr_lea_moveq_move_dbra_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 19 into d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `advance_sprite_command_frame`: Increments a global frame counter, resets it to zero when it reaches a limit, and calls another routine four times for sprite slots at chip memory offsets from a base.
- `process_command_and_apply_audio`: Reads a command entry from a table indexed by a counter, resolves its sprite data pointer and dimensions from lookup tables, then dispatches audio sub-commands (type 3) or writes DMA/audio control registers including DMACON and AUD0LCH for up to 300 iterations.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `dispatch_command_type_handler`: Reads the low nibble of the command word at offset 2 in the structure pointed to by a6 and branches to one of several handlers (types 0 through 4, plus additional types B through F) that adjust position fields at offsets 16 and 18 with wrapping bounds, copy values into the output structure via a5, toggle a flag byte, or write to CIAA_PRA for fire-button control.
- `frag_lea_move_bsr_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then copies 199 to d0, then loads the address of a fixed memory address into a1, then calls another routine (5 times in a row), then loops back while counting down d0, then returns.
- `decode_run_length_byte_stream`: Reads control bytes from the buffer in a0: a positive count causes that many subsequent bytes to be copied literally to the output in a1, while a negative count causes the next single byte to be repeated that many times into the output; it stops after writing 39 bytes total or when it encounters the sentinel value 65408.
- `copy_word_planes_to_buffer`: Loops nineteen times, copying one word from each of four source tables (spaced twenty-eight bytes apart) into a destination buffer pointed to by a4 at byte offsets 0, 8000, 16000, and 24000, advancing the destination pointer by two bytes each iteration.
- `frag_move_lea_st_rts`: Short code fragment that copies 9984 to the status register, then loads the address of a fixed memory address into a1, then copies 0 to the memory at an offset from a1, then copies 136 to the memory at an offset from a1, then sets a fixed memory address to all ones, then copies 7952 to a fixed memory address, then copies 49160 to a fixed memory address, then copies 8448 to the status register, then returns.
- `build_descriptor_table_from_header`: Reads pairs of bytes from a header table starting at a global address, computing for each entry a height times width times eight byte size, then stores the height and width words plus a running pointer into a descriptor table and advances a separate data-area pointer by that computed size; exits early if the first byte read is zero.
- `render_scroll_view_with_blt`: Computes horizontal and vertical scroll offsets from direction data in d0 and d1 by indexing into lookup tables, then calls a helper routine to prepare graphics state.
- `frag_moveq_move_subq_add_dbra_rts`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d3, then subtracts 1 from d3, then adds a fixed memory address to d0, then loops back while counting down d3, then adds d0 to d0 (2 times in a row), then returns.
- `combine_four_planes_with_or`: Takes a word count in d0, divides it by four to get the iteration count, then loops combining one word from each of four interleaved source planes (separated by the stride in d7) using bitwise OR into d3 and stores the result sequentially into a global buffer at address 554a8.
- `compute_scroll_offset_from_direction`: Computes a scroll offset from direction data in d1, storing two source pointers (a0, a1) into global variables, then derives horizontal and vertical offsets by clamping against boundary values of 40 and 34.
- `copy_tile_block_to_vram`: Reads a tile index from a lookup table indexed by a global counter, multiplies it by 64 to find a source block in a tile data table, then copies 32 words from that block into chip RAM at offset 324 of a base structure, spreading each word across four rows spaced 8000 bytes apart in a 16-by-16 grid.
- `format_nibble_pairs_to_buffer`: Clears a global word at offset 0 and sets the counter at offset 6 to three, then converts each nibble of the value in d2 into a character from a table at offset 22, pushing them backwards into a buffer starting at offset 20.
- `blit_masked_byte_sprite_rows`: Loops 8 times reading a byte mask from a table at offset 23382 in the source, ANDing it with a global mask at 23306 and then ORing selected bits into four bitplane destinations spaced 32768 bytes apart, advancing the destination by 40 bytes each iteration.
- `tiny_clr_addi_rts`: Small routine of 3 instructions that clears d0, then adds 10 to d1, then returns.
- `parse_byte_sprite_command_stream`: Reads bytes sequentially from a command buffer pointed to by a1, dispatching on each byte value: zero terminates the loop, thirteen calls a masked byte sprite blit routine, and one hundred twenty-four calls a small helper that advances d1 by ten.
- `blit_masked_word_sprite_rows`: Selects a 16-bit pattern from a table at offset 12164 based on a value in d2, then loops 16 times writing that word to four bitplane destinations spaced 32768 bytes apart after clearing them and conditionally ORing with bits selected by flags in d3.
- `tiny_clr_addi_rts_2`: Small routine of 3 instructions that clears d0, then adds 20 to d1, then returns.
- `parse_word_sprite_command_stream`: Reads bytes sequentially from a command buffer pointed to by a1, dispatching on each byte value: zero terminates the loop, thirteen calls a masked word sprite blit routine, and one hundred twenty-four calls a small helper that advances d1 by sixteen.
- `render_sprite_planes_to_chip`: Calls another routine with a count of 6 and a value of 152, then reads three byte values at offsets 16, 17, and 18 from the structure in a6 and calls a plane-copy routine three times, each time targeting a different destination offset (24832, 24838, 24850) within chip memory relative to a global pointer.
- `copy_or_clear_word_sprite_planes`: If a count in d0 is nonzero, looks up a source pointer via two indexed tables and copies 16-bit words from four interleaved bitplane strips into the destination for 32 rows spaced 40 bytes apart.
- `decompress_byte_sprite_to_screen`: Reads a global state variable, resets a countdown if it changed, then selects one of several destination offsets in chip memory based on the state value.
- `blit_masked_word_tile_columns`: Computes a destination address in chip memory from a global pointer and coordinates, fetches a 16-bit mask from a table at offset 23338, then loops over rows applying the mask to four bitplane positions spaced 32768 bytes apart.
- `shuffle_and_clear_bitmapped_table`: Initializes two 200-entry tables with descending indices and arithmetic offsets, shuffles them using a pseudorandom generator, then iterates through the shuffled table to clear bits in a bitmapped memory region pointed to by a global pointer.
- `shuffle_tables_and_composite_bitplanes`: Calls three subroutines, then fills a 200-entry table at a fixed address with descending values from 199 to 0 and another 200-entry table at 55102 with ascending values in steps of 40.
- `frag_bsr_lea_moveq_move_dbra_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 19 into d1, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then loops back while counting down d1, then returns.
- `frag_moveq_lea_move_clr_dbra_rts`: Short code fragment that loads 19 into d1, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then copies the memory at a1 to the memory at a2 (advancing a2), then clears the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_moveq_bra`: Short code fragment that loads 255 into d5, then loads 240 into d6, then jumps to another point in the code.
- `advance_pseudorandom_number_generator`: Updates a 32-bit global variable by multiplying it with constant 3534 using 16-bit partial products and storing the result back.
- `find_overlapping_object_entry`: Scans a table of 64 entries at offset a fixed address, each 36 bytes wide, checking whether a bounding box defined by fields at offsets 0 and 2 overlaps the rectangle formed by coordinates in d0/d1 and d2/d3.
- `initialize_level_display_buffers`: Copies 4500 longwords from a fixed source to a working buffer, calls several subroutines to process the data, doubles 16 word values into another buffer, conditionally copies 16 more words from a second source, and finally loads a pointer to offset a fixed address into a6 before returning.
- `process_entity_state_and_joystick`: Processes an entity's state by reading its animation frame index at offset 34, indexing into a table at a fixed chip-memory address to retrieve direction-specific values, and clamping or adjusting fields at offsets 0, 2, 4, 12, and 24 based on those values.
- `compute_scroll_offset_and_render`: Reads two word values from offsets 0 and 2 of a structure in a6, adds constants eleven and two respectively, conditionally adjusts the vertical value based on bit zero of offset seven, selects a speed constant of twenty-seven or one hundred depending on whether offset six is greater than seven, then tail-calls another routine with these computed values in d0, d1, and d2.
- `handle_object_interaction_and_update`: Checks a global flag at offset 57666 against decimal 47, compares the word at offset zero of the structure in a6 against decimal 185, calls another routine with d0 and d7, then indexes into a table at offset 680d0 using d7 multiplied by thirty-six to read a type field at offset six.
- `check_object_collision_flag`: Reads a word from the structure in a6, adds 8 to it as an x-coordinate, reads the next word as a y-coordinate, then calls another routine with constants 16 and 26 to test for overlap.
- `adjust_entity_position_with_collision`: Reads a word at offset 24 of the structure in a6 as a step value; if nonzero and not negative, computes a target position by adding an offset derived from offset 22 to the current position at offset 0, looks up a collision flag via a two-level table index into a global byte array, and if no collision is found subtracts the step from the entity's position word.
- `copy_interleaved_word_rows`: Copies 127 iterations of six interleaved 16-bit words from a source buffer to a destination buffer, both starting at offset 322 of structures pointed to by two global pointers.
- `copy_longwords_to_display_buffer`: Copies 10 consecutive longwords (40 bytes) from the global data area at offset 27788 to the buffer starting at offset 29208 using sequential post-increment moves, then returns.
- `update_bouncing_object_position`: Tests a word at offset 26 of the structure in a1; if zero, calls another routine with argument 64 and exits on failure.
- `move_objects_with_bounce_clamp`: Loops twice over two consecutive 36-byte structures starting at a fixed address.
- `manage_spawning_object_state`: Checks whether the field at offset 34 of the structure in a0 is negative.
- `handle_multi_phase_object_lifecycle`: When the field at offset 34 of the structure in a0 is negative and a global counter is non-negative, it scans up to 128 entries starting at a fixed address looking for one with type 65 at offset 6 and matching layer at offset 34.
- `process_level_33_object_sequence`: Checks whether a global variable equals 33.
- `process_level_1_object_sequence`: Checks whether a global variable equals 1.
- `conditionally_set_flag_variable`: Tests a global word at offset 27786 and exits if it is not positive.
- `decrement_timer_and_check_items`: Decrements a global variable by 1, then calls another routine twice in sequence with arguments 41 and 43.
- `clear_item_flags_and_switch_scene`: Calls another routine with argument 47, then with argument 42.
- `advance_gate_state_and_clear_items`: Reads a word at offset 16 of the structure in a1.
- `clear_entry_and_set_type_code`: Calls a search routine twice, first with value 48 in d0 and then with value 29 in d0, exiting early if either call fails.
- `search_table_for_matching_id`: Loads a chip-memory table base into a0, then checks up to three entries from a byte array at offset 16 of the structure in a6 by multiplying each byte by 36 and comparing the result against the word at offset 6 of the corresponding table entry.
- `increment_counter_under_conditions`: Checks a global counter at a fixed address: if it is less than 15 and not greater than zero, it verifies that the byte at offset 34 of the structure in a6 equals 32, that the word at offset 2 is at least 84, and that the word at offset 0 is between 148 and 179 inclusive.
- `initialize_table_entry_flags`: Loops 64 times over a table starting at a fixed chip-memory address, stepping by 36 bytes each iteration.
- `update_sixty_four_object_positions`: Increments a global counter masked to two bits, reads a word from offset 6c8a clamping it to five, stores related values at offsets 53242 and 533de, then loops sixty-four times over a structure array starting at offset 680d0 with stride thirty-six bytes.
- `update_entity_state_machine`: Processes the entity at chip-memory offset 680AC by reading its type from offset 34, advancing a frame counter at offset 26, and updating position fields at offsets 0 and 2 using direction-dependent lookup tables.
- `test_entity_overlap_conditions`: Compares the type byte at offset 34 of a structure in a1 against a global variable, then performs bounding-box overlap tests between the coordinates at offsets 0 and 2 of the structure in a6 and those of the other structure.
- `add_bcd_bytes_to_structure`: Saves the structure pointer in a6, replaces it with a pointer to a fixed address, clears the carry flag, then performs four successive abcd (add BCD with extend) operations adding signed bytes from the buffer pointed to by a5 into consecutive byte positions at offsets 0 through 3 of the target structure.
- `swap_globals_write_cop1jmp`: Swaps two longword values between global variable pairs at offsets 28098/28102 and 27770/27774, writes the first swapped value to the COP1JMP hardware register, then branches unconditionally to another routine.
- `set_copjmp_and_audio_pointers`: Stores fixed long values into four global variables (two pointer pairs), writes one of those values to the COP1JMP hardware register, then calls another routine.
- `handle_vblank_interrupt_and_clear_screen`: Calls another routine, then clears 8000 longs of chip memory starting from a global pointer using a loop with a counter initialized to 7999.
- `frag_move_tst_bne_rts_movea_dbra`: Short code fragment that copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns, then copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_movea_dbra_rts_3`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `initialize_entity_array_from_template`: Loops 64 times to initialize each 36-byte entity slot in a global array by writing sentinel value fc19h at offset 0 and an incrementing index at offset 18.
- `initialize_fields_by_type_code`: Compares the word at offset 6 of the structure in a4 against nine different constants (16, 22, 25, 30, 33, 89, 65, 88, 80) and for each match sets specific fields within the structure: clearing or writing values to offsets 4, 8, 14, 24, and 26, and in one case clearing a global variable.
- `reset_audio_channels_and_dmacon`: Disables interrupts, runs two nested delay loops using dbra, then writes the value 56022 to all four AUD0LCH through AUD3LCH registers, sets each channel length register to 1, each volume register to 64, and finally writes 32783 to DMACON to enable DMA. A second entry point runs similar delay loops and clears a global variable instead of configuring audio.
