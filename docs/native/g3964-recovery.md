# Game 3964 (huckleberry hound in hollywood capers (1993)(quex development)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03964). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915744 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 46 raw-word lines |
| Functions named and described | pass, 98 of 98 named (0 author symbols), 98 of 98 described (33 by rule, 63 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2368 of 2368 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3374 of 3374 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 360 |
| code | 11180 |
| data | 512863 |
| padding | 685 |
| unused | 390656 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Huckleberry Hound in Hollywood Capers (1993)(Quex Development).adf:.exe | 2 | 263 | 7 |
| Huckleberry Hound in Hollywood Capers (1993)(Quex Development).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1809 | 53 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 805 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 254 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| Huckleberry Hound in Hollywood Capers (1993)(Quex Development).adf:.exe#unpacked | 3 | 218 | 10 |

## Cases handled

- runtime segment an address (play-k3r1s0): 1426 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 485 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 193 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- huckleberry hound in hollywood capers (1993)(quex development)/Huckleberry Hound in Hollywood Capers (1993)(Quex Development).adf:.exe: crunched executable decrunched by XFDMaster (PowerPacker 4.0 (xfd), 476104 -> 733928 bytes), 319 of 319 windows confirmed in reference RAM: recovered as a hunk executable

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_graphics_system` (.exe#unpacked): Initializes the graphics system by setting up hardware registers, opening and closing libraries, configuring DMA channels, and clearing sprite pointers. Kind: disk hardware check. Pass path: The routine initializes graphics system and manipulates CIAB_PRB (port B of CIAB), which is commonly used for disk drive control and hardware checks. The specific sequence of setting/clearing bits in CIAB_PRB followed by a call to OpenLibra.

## Functions


### Huckleberry Hound in Hollywood Capers (1993)(Quex Development).adf:.exe

- `process_hunk_headers`: Reads and processes Amiga hunk headers from a data structure, allocating memory blocks based on header values and copying data between allocated regions.
- `decrement_and_loop`: Decrements a word value in register d1 until it reaches zero, then returns immediately without performing any other operations.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decode_and_copy_data`: Decodes data using bit shifting operations and copies decoded values to memory locations while managing loop counters.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_and_rotate_bits`: Processes bit shifting and rotating operations on data from registers d4 and d5, updating a counter in register d1 through a decrementing loop.

### Huckleberry Hound in Hollywood Capers (1993)(Quex Development).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_bra`: Short code fragment that loads 52 into d1, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d1, then copies 6 to the memory at an offset from a4, then copies 257 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 104 into d1, then copies 260 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_subi_bra`: Short code fragment that copies 156 to d1, then copies 259 to the memory at an offset from a4, then copies 6 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then subtracts 5 from d0, then copies d0 to the memory at an offset from a4, then copies 9 to the memory at an offset from a4, then jumps to another point in the code.
- `update_sprite_frame_counter`: Writes frame constants into fields of a structure pointed to by a4, computes a new tile or frame index from bit 3 of a word at offset 0 and a counter at offset 6, updates a word at offset 8, shifts the flags word right by one after clearing bit 3, and loops back unconditionally.
- `load_audio_and_jump_to_handler`: Calls another routine with a PC-relative table in a0, saves a global word from offset six hundred twenty-two onto the stack, then calls a blitter setup routine with a source address and a count of one hundred fifty-two.
- `initialize_game_memory_and_coprocessor`: Copies 3999 longwords from chip RAM at address 35458 to address an address in a loop, then clears several global variables including one at absolute address 67875 and another word variable.
- `decrement_sprite_frame_counters`: Decrements a global frame counter; if it reaches zero, copies a block of data from one buffer to another and returns.
- `blend_sprite_planes_masked`: Repeatedly reads pairs of 32-bit source words from a1 and a mask word from a6, computes per-pixel transparency by ANDing each source with the mask and ORing the halves together to form a combined alpha key, then inverts that key to produce a write-mask.
- `copy_copper_list_and_clear_bitmaps`: Copies 720 copper list entries (each consisting of two longs plus a masked third long with six zeroed words) from a source table at chip RAM address to a destination starting at address , then copies an additional 800 longs from the same source.
- `init_copper_and_clear_bitmaps`: Copies 4000 longs from a source table to chip RAM at a fixed address, sets COP1LCH and COP2LCH copper list pointers, enables interrupts via INTENA and DMA via DMACON, writes CIAB port B, calls a sub-routine with the passed pointer, then clears bitplane data in a 20-column by 16-row bitmap grid using OR/AND masking from a lookup table at 27424.
- `process_keycode_command_buffer`: Accumulates incoming key codes into a 16-entry ring buffer, stopping at code 28 which triggers command processing.
- `convert_text_and_fill_word_table`: Checks whether a byte at a global variable equals the space character (32); if so, it loops subtracting 32 from each successive byte starting at that address until a negative byte is found, then sets that byte to -1.
- `translate_bytes_via_lookup_table`: Reads a pointer from a global variable at address 26714 and uses it to index into a source buffer, reading one byte per iteration.
- `frag_addq_move_bsr_rts`: Short code fragment that adds 1 to the memory just below a6 (moving a6 down), then copies 0 to a fixed memory address, then calls another routine, then returns.
- `frag_bsr_cmp_beq_bgt_bra`: Short code fragment that calls another routine, then compares d0 with a fixed memory address, then branches if the last result was zero, then branches if the comparison was greater, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_eori_lsl_ori_andi_dbra_rts`: Short code fragment that copies a fixed memory address to d7, then exclusive-ors 1 into d7, then shifts d7 left by 2, then merges 121 into d7, then copies d7 to a fixed memory address, then masks d7 with 117, then copies d7 to a fixed memory address, then copies 45056 to d7, then loops back while counting down d7, then returns.
- `frag_tst_bne_move_nop_dbra_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 253 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 247 to a fixed memory address, then copies 45056 to d7, then loops back while counting down d7, then returns.
- `frag_bclr_bset_move_dbra_btst_bne_addi`: Short code fragment that clears bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 3000 to d7, then loops back while counting down d7, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_bset_bclr_move_dbra_btst_bne_subi`: Short code fragment that sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 3000 to d7, then loops back while counting down d7, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_eori_cmpi_beq_bsr_bset_rts`: Short code fragment that exclusive-ors 1 into a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then calls another routine, then sets bit 2 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 2 of a fixed memory address, then returns.
- `read_disk_tracks_via_dma`: Disables DMA, computes track and sector offsets from the input parameters, then enables disk DMA by setting the audio divider to zero and writing a sync longword pattern.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 16 to the memory at an offset from a6, then returns.
- `frag_tst_beq_lea_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a6, then copies 15 to the memory at an offset from a6, then copies 1920 to the memory at an offset from a6, then returns.
- `dispatch_sprite_slot_update`: Checks a global flag and if nonzero saves registers, loads the blitter base address into a6, indexes into a table using d0 shifted left by 4 to obtain an entry pointer, reads a word from it, then branches on another global flag to call either one of two subroutines for updating sprite slots before restoring registers.
- `initialize_sprite_slot_zero`: Sets up a control word at offset 150 of the structure in a6 to 3 and a value at offset 154 to 384, calls another routine with d0 equal to 5, then copies fields from the returned data into offsets 160 through 184 of the structure.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `initialize_sprite_slot_one`: Mirrors the structure of R1 but operates on offsets 192 through 216 of the structure in a6, setting control word at offset 150 to 12 and value at offset 154 to 1536 before calling another routine with d0 equal to 5.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `frag_move_cmp_beq_dbra_rts`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then copies the top of the stack to d0, then loops back while counting down d0, then returns.
- `relocate_pointer_table_entries`: Loads the address of a table in a0 and its base in a1, then loops through 8-byte entries.
- `initialize_game_and_run_main_loop_2`: Sets up the Amiga by disabling all interrupts and DMA, installing a copper list pointer, raising the processor priority, then initializes game state variables including clearing flags and setting counters.
- `initialize_game_and_run_main_loop`: Initializes Amiga custom chips by setting COP list pointers, enabling interrupts and DMA, configuring CIA port B, then initializes game state variables including timers, counters, and flags through several sub-routines.
- `update_coplist_pointer`: Reads a 16-bit value from offset two of a global structure; if zero, jumps ahead to set the COP2 lower byte register to the first word of that structure.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `configure_blitter_scroll_registers`: Clamps a frame counter in d0 to the range zero through three hundred ninety-nine, computes a delta from a global position variable, and advances that position by up to two steps.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `store_pointers_and_control_word`: Stores the contents of a0 into offset 80 of the structure in a6, a1 into offset 84, and writes the constant value 12820 (hex 3214) as a word to offset 88, then returns.
- `process_input_state_changes`: Reads a 16-bit global index, uses it to look up bytes from three separate tables at offsets a fixed address, a fixed address, and a fixed address.
- `frag_andi_lea_bra`: Short code fragment that masks d1 with 255, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `load_descriptor_and_relink_table`: Masks d0 with 63, indexes a byte table to get a multiplier times 40 into a descriptor table, and calls another routine with the resulting address.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `frag_st_clr_move_bsr_jmp`: Short code fragment that sets a fixed memory address to all ones, then clears the memory at an offset from a6 (4 times in a row), then copies 15 to the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `copy_pack_data_blocks`: Reads two 16-bit values from a table indexed by d1, then copies data between chip memory and a buffer in blocks of 512 bytes each.
- `decompress_lz77_stream`: Reads flag bytes bit-by-bit via a helper routine; for each clear flag bit, copies one literal byte from the source buffer in a5 to the output buffer in a6.
- `read_stack_words_and_test_parity`: Reads a byte from the stack via a5, rotates it right by 8 bits into d7, and repeats this for 4 iterations using a dbra loop.
- `check_conditional_bits`: Returns immediately if the 31st bit of a 32-bit value is set or if the 0th bit of a 16-bit value is clear; otherwise it returns.
- `shift_bits_from_packed_buffer`: Loops over a count in d0, shifting a 32-bit value in d7 left by one bit each iteration and accumulating carry bits into d1 via addx.
- `frag_btst_ori`: Short code fragment that tests bit d5 of d4, then tests bit d3 of d0, then tests bit d0 of the memory just below a0 (moving a0 down), then merges 32 into d0.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 65535 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `validate_mk_header_build_entity_table`: Checks for a magic signature at offset 1080 of the structure in a0; if absent, clears several word fields in the entity state structure at a6 and returns.
- `process_four_entity_command_slots`: Processes four entity slots at offsets 160, 176, 192, and 208 of the structure in a6 by calling a command dispatch routine for each slot with its corresponding descriptor table entry.
- `process_entity_command_dispatch`: Processes an entity slot pointed to by a5, extracting command nibbles from offsets 0 and 2 to select a 30-byte descriptor entry from a table indexed in a3, then populates the entity structure with position, velocity, and animation data derived from that descriptor.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 3 into d0, then copies the memory at an offset from a6 to d1, then compares d1 with the memory at an offset from a6, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `dispatch_entity_command_nibble`: Calls another routine, then reads the low nibble of the 16-bit word at offset 2 of the structure in a5 as a command selector and branches to one of several handlers (nibbles 0 through 7, A, and E).
- `dispatch_entity_movement_command`: Reads a 16-bit value at offset 16 of the structure in a5 and copies it to offset 6 of the structure in a2 as a default return.
- `find_nearest_platform_position`: Searches a 75-entry table of 16-bit values (indexed by a byte at offset eighteen of the structure in a5 multiplied by seventy-four) to find the first entry greater than or equal to the low twelve bits of the word at offset zero, then stores that value into the word at offset twenty-four.
- `update_scroll_position_with_bounds`: Reads a 16-bit target at offset twenty-four of the structure in a5; if nonzero, adds or subtracts a speed byte from offset twenty-three to the current position at offset sixteen depending on a direction flag at offset twenty-two, clamping the result to the target and clearing it.
- `update_scroll_offset_and_timer`: Processes multiple sub-tasks based on a control byte at offset 3 of the structure in a5: updates horizontal scroll position using a lookup table and direction flags, clamps vertical scroll to 0–64, advances timers by adding scaled values from the table, and sets event flags at offsets 128–132 of the structure in a4.
- `dispatch_command_nibble_handlers`: Calls another routine, then reads the low nibble of byte offset 2 in the structure pointed to by a5 as a command selector and branches to one of several handlers based on values 9, 11, 12, 13, 14, or 15, defaulting to a shared handler.
- `dispatch_entity_subcommands_via_a5`: A large dispatch routine that reads a nibble from offset three of the structure in a5 and branches on its value.
- `advance_pattern_animation_frame`: Reads a byte at offset 31 of the structure in a5, shifts it right by 4 bits, and if nonzero looks up a signed delta from a small table indexed by that value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_vblank_and_reset`: Waits for the vertical beam position register to reach two specific values, then loops twice more while waiting for each.
- `copy_startup_code_to_chip_ram`: Raises the interrupt priority to supervisor level seven, sets the stack pointer to chip RAM address eighty thousand, clears COLOR00, then copies one hundred twenty words from a PC-relative source table into chip RAM starting at offset one hundred ninety-two in a dbra loop.
- `copy_bytes_via_a6_table`: Saves all data and address registers, subtracts 67718 from a6 to form a base pointer, then loads a source start pointer from offset 272 and a source end pointer from offset 276 of that base.
- `execute_nop_padding_block`: Contains twenty consecutive nop instructions followed by an rts.
- `iterate_table_call_glyph_renderer`: Loads a pointer to a byte table into a0 and initializes d2 to 7.
- `render_character_glyph_bitmaps`: Computes a destination address in a bitmap buffer at 8096C by indexing with d0 shifted right by 3 and d1 multiplied by 80.
- `fill_chip_memory_block`: Writes a 20-by-8 grid of 16-byte entries into chip memory starting at offset 48, where each entry consists of a 32-bit value initialized to the constant an address and incremented by an address for each successive column, followed by two pairs of a 16-bit tag (386 then 390) interleaved with consecutive 16-bit words read from a source table in program memory.
- `fill_trap_nops_conditionally`: Reads a 16-bit flag word from offset 1328 of the structure in a5 and, if bit 0 is clear, writes five longwords of value a fixed address (two NOP instructions) to offsets 294 through 310; then if bit 1 is clear, writes five more such longwords to offsets 314 through 330.
- `initialize_custom_chips_and_coprocessor`: Waits until a flag at offset six of a6 is clear, then toggles bits seven and three of CIAB_PRB four times.
- `reset_fields_from_defaults`: Tests a byte at offset 6 of the structure in a6 and branches back to itself while nonzero; otherwise fills three 16-bit fields at offsets 150, 154, and 156 with 32767, then loads a long into a global variable from a PC-relative table, overwrites offsets 154 and 150 with the next two words from that table, and stores two longs from subsequent PC-relative data at offsets 128 and 132 of the structure.
- `install_interrupt_handler_vector`: Loads the address of a handler routine at PC-relative offset 18 into a0, stores that pointer into the Amiga operating system variable at absolute address 128 (the system's user exception or trap dispatch hook), and then executes a trap instruction number 0 to invoke the supervisor.
- `set_interrupts_copy_handler_table`: Raises the interrupt priority to level 7, sets the custom chip DMACON and INTENA registers to 32767, then copies twenty longwords from a PC-relative source table to a computed destination address in fast RAM via a loop using DBRA, and returns.
- `frag_lea_pea_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a1, then pushes the address of the memory at a1 onto the stack, then copies 22481 to d0, then copies the memory at a2 (advancing a2) to the memory at a1 (advancing a1) (2 times in a row), then loops back while counting down d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_block_jump_to_next`: Loads the address 1536 into a1, pushes it on the stack, then copies longwords from the buffer pointed to by a2 into a1 in pairs for 22537 iterations using DBRA, and finally jumps unconditionally to the address stored at offset 230 of the copied data.

### Huckleberry Hound in Hollywood Capers (1993)(Quex Development).adf:.exe#unpacked

- `system_startup_routine`: Performs system startup operations including waiting for vertical blank interrupts, checking input states, calling initialization routines, and setting up memory management.
- `setup_system_memory`: Initializes system memory by setting up stack pointers, clearing DMA registers, copying code fragments, and configuring interrupt handlers.
- `copy_string_data`: Copies bytes from a source table to a destination buffer using pointer arithmetic and a comparison loop until the pointers meet.
- `frag_move_st_rts_2`: Short code fragment that copies 19065 to d0, then copies d0 to a fixed memory address (4 times in a row), then copies an address to a fixed memory address, then copies 20081 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `process_text_characters`: Iterates through a text string, skipping negative values and zero bytes, calling another routine for non-zero characters and incrementing counters.
- `copy_glyph_data`: Processes character input by indexing into a lookup table and copying glyph information to output locations with specific byte offsets.
- `initialize_color_table`: Writes predefined 32-bit values to a color table structure in memory, incrementing a value with each iteration and using nested loops for data placement.
- `clear_dma_registers`: Clears specific DMA-related registers in a structure based on bit tests of a control word, writing identical 32-bit values to multiple memory locations.
- `initialize_graphics_system`: Initializes the graphics system by setting up hardware registers, opening and closing libraries, configuring DMA channels, and clearing sprite pointers.
- `set_default_values`: Sets multiple word-sized values to 32767 in a structure and copies data from a program counter relative table to fixed memory addresses.
