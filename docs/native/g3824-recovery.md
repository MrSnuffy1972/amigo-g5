# Game 3824 (gold hunter (1989)(o. otterbach)(de)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03824). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908000 top-level bytes in 75 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 18 of 18 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 489 of 489 named (0 author symbols), 489 of 489 described (177 by rule, 298 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 812 of 812 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 128754 bytes, 36 functions |
| Independent decoder cross-check (Ghidra against capstone) | 14865 of 14865 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 315621 |
| code | 67048 |
| data | 282336 |
| padding | 17203 |
| unused | 225792 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 759 | 27 |
| type | 2 | 401 | 15 |
| echo | 2 | 241 | 10 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:intro | 2 | 83 | 3 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:liesmich | 2 | 138 | 18 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:1 | 2 | 5071 | 143 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:2 | 2 | 994 | 41 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:3 | 2 | 5059 | 143 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:4 | 2 | 139 | 19 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 536 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 312 | 23 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 2 |
| Gold Hunter (1989)(O. Otterbach)(De).adf bytes 614400-619520 (code never loaded by a reference run) | 1 | 211 | 8 |
| Gold Hunter (1989)(O. Otterbach)(De).adf bytes 623104-623616 (code never loaded by a reference run) | 1 | 0 | 0 |
| Gold Hunter (1989)(O. Otterbach)(De).adf bytes 624128-625152 (code never loaded by a reference run) | 1 | 0 | 0 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:intro#unpacked | 1 | 878 | 28 |
| Gold Hunter (1989)(O. Otterbach)(De).adf:s_guardian (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf: file 5 (header 36 bytes, blocks hold 488): its blocks are judged as raw blocks outside the filesystem
- runtime segment an address: 403 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 299 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 32 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf: bytes 614400-619520 look like code no run loaded: recovered position-independently (load address unknown)
- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf: bytes 623104-623616 look like code no run loaded: recovered position-independently (load address unknown)
- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf: bytes 624128-625152 look like code no run loaded: recovered position-independently (load address unknown)
- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf:intro: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 28576 -> 119498 bytes), 20 of 20 windows confirmed in reference RAM, loaded at an address: recovered as u16
- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf:s_commander: looks code-like by opcode density but its bytes are proven data: UNITFIX: file s_commander (4472 bytes) proven by fmtread gfx-sprite: fmtread fmtread-47 whole file proven: xprove sprites: 43 chain(s), 43 sprites, 1032 lines, each chain ends 0,0, tiles 4472 bytes
- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf:s_guardian: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- gold hunter (1989)(o. otterbach)(de)/Gold Hunter (1989)(O. Otterbach)(De).adf: 3 logged loads cover 6656 bytes of the image
- 4 never-loaded region(s), 123634 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Gold Hunter (1989)(O. Otterbach)(De).adf:intro
- Gold Hunter (1989)(O. Otterbach)(De).adf:intro#unpacked

## Copy protection found

- none found

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_object_definition_fields`: Reads multiple fields sequentially via repeated subroutine calls into consecutive offsets of a structure, including pointer lookups indexed by previously stored values.
- `compute_output_buffer_offsets`: Reads a byte from a table indexed by the value at offset 0 of the structure in a1, stores it at offset 20, computes an index as that value times four plus one and stores it at offset 24, then calls two dispatch routines via function pointers to allocate or prepare a buffer.
- `copy_bytes_to_output_buffer`: Computes a length as the value at offset 12 of the structure in a1 plus 11, stores it at offset 16, and sets a counter at offset 80 to the value at offset 20 minus 1.
- `initialize_object_and_find_next`: Initializes an object's properties by copying data from a source structure and setting specific fields like type and state, then searches through a list of objects to find the next available slot or valid target based on a comparison value.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `store_object_field_and_test`: Stores the long at offset 64 of the structure in a1 into offset 108, then sets up parameters (offset 48 as d3, constant 320 as d2, offset 52 as d1, constant 92 as d0, and an address from offset 1136 of another structure shifted right by two as a3) and calls a dispatch routine via a function pointer.
- `reset_object_and_clear_list_entries_2`: Stores a value from offset 28 of the structure in a1 into a list at offset zero plus the sum of offsets 36 and 40 scaled by four, then calls two dispatch routines via a function pointer with type 92.
- `reset_object_and_clear_list_entries`: Calls a dispatch routine multiple times via a function pointer to reset fields at offsets 128 and 132 of the structure in a1, copies four longwords from offsets 92-104 into registers d1-d4, then conditionally clears a longword in a table indexed by offset 36 plus offset 40 of the structure scaled by 4.
- `initialize_linked_list_node_2`: Initializes a linked-list node pointed to by a1 using data from a table indexed by d1 in a0, allocating two sub-structures via dispatch calls and storing their pointers at offsets 12 and 16 of the node.
- `initialize_linked_list_node`: Calls a dispatch routine to obtain a value stored at offset 24 of the structure in a1, sets bit 0 of the flags word at offset 32, then conditionally reads a pointer from a table indexed by the first longword of the structure and stores it at offset 36.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `frag_tst_bne_lea_move_lsr_bra`: Short code fragment that tests d3, then branches if the last result was not zero, then loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then jumps to another point in the code.
- `fetch_table_entry_by_index`: Reads the longword at offset 8 of the structure in a1, shifts it left by 2 to form an index, reads the longword at that indexed offset from the table in a0, and stores the result at offset 12 of the structure.
- `frag_move_lsl_tst_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 1000 to d1, then jumps to another point in the code.
- `frag_move_lsl_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `copy_fragment_data_between_tables`: Copies fields from a source structure in a1 into indexed entries of two parallel tables in a0, using the index at offset 0 of the source shifted left by 2.
- `copy_bytes_between_table_regions`: Reads the byte at the table in a0 indexed by offset 16 of the structure in a1 shifted left by 2, stores it as a count at offset 28 of the structure, then loops from index 0 while that index is less than or equal to the count.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `frag_clr_moveq_add_lsr_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 4 into d2, then adds a1 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `pop_and_unlink_list_node`: Calls a dispatch routine to allocate an index stored at offset 12 of the structure in a1, clears the corresponding table entry in a0, then calls another dispatch routine to read a value from a table indexed by the first longword of the structure.
- `frag_moveq_movea_jsr_lsl_move_bra`: Short code fragment that loads 16 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_offset_and_call_handler`: Adds the long at offset 4 of the structure in a1 to the constant 3, copies the result into d2, then loads the long at offset 0 of that structure into d1.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.

### type

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found in a field at offset 4 of each node.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_fragment_and_load_tiles`: Clears several fields at offsets 212, 216, 220, 224, 228, and 232 of the structure in a1, then queries tile data via subroutine calls.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_blt_pointers_from_fragment_state`: Computes a Blt index by combining the long at offset 216 of the structure in a1 (shifted left by 2) with the long at offset 220, reads a byte from a table in a0 at that index into d2, then sets up a blit call via a function pointer in a5 using a computed BltA path and a base loaded from offset 296 of a2.
- `dispatch_fragment_event_type`: Computes a byte index from two longs at offsets 216 and 220 of the structure in a1, reads a byte from a0 at that computed offset, then calls through a5 with function code 236.
- `advance_fragment_state_and_initialize`: Increments a counter at offset 220 of the structure in a1, then compares it against a byte value indexed from a table in a0.
- `initialize_game_object_state`: Sets a global variable at offset 616 of the structure in a2 to 1, then repeatedly calls a routine via a5 with size 228 and various source pointers from offsets 216, 220, 148, 248, and 292 of that structure.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 228 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `read_character_and_dispatch_on_code_2`: Tests a flag at offset 612 of the structure in a2; if nonzero, reads a 16-byte value into a1 via successive calls with different parameters (offsets 296, 216, 148, 224), then compares the result against -1 and other values to branch through an indirect jump table in a6.
- `read_character_and_dispatch_on_code`: Calls a routine to read a value from the structure in a1 using a fixed size of 16 bytes.
- `deallocate_object_memory_blocks`: Tests two global variables at offsets 604 and 608 of the structure in a2; if nonzero, calls a routine via a5 with command 12 to free memory blocks pointed to by offsets 244/252 and 248/256 respectively.

### echo

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a global pointer at offset 356, tracking the maximum value found in a field at offset 8 of each node.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `compute_echo_buffer_index_range_3`: Stores a value shifted right by 2 into the pointer in a1, then calls a function via a5 with parameters derived from offsets 424 and 448 of a structure (shifted right by 2, constant 154).
- `compute_echo_buffer_index_range_2`: Looks up an entry in a table indexed by the value at offset 0 of the structure in a1, retrieves two values via function pointer calls (indices 340 and 348), stores them along with a byte from a nested table lookup into offsets 328, 332, and 336 of the structure, then clamps the count at offset 328 to be at least 1 and no greater than the value at offset 336.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_echo_buffer_index_range`: Sets a counter at offset 328 of the structure in a1 to 1, checks two conditions (a table entry and a value at offset 332), then computes an index by adding offsets 328 and 332.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `advance_and_sample_counter`: Copies the value at offset 336 of a structure in a1 to offsets 332 and 340, then loads offset 328 into d1 and stores it at offset 344.
- `frag_move_lsl_tst_bne_moveq_movea_jsr_b`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 10 into d1, then copies 352 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `check_flag_and_dispatch_commands`: Tests a long at offset 584 of the structure in a2; if zero it branches away.

### Gold Hunter (1989)(O. Otterbach)(De).adf:intro

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Gold Hunter (1989)(O. Otterbach)(De).adf:liesmich

- `run_help_menu_loop`: Initializes the program by calling setup routines, opening a file via DOS, and reading packed data with a bit reader.
- `check_key_and_refill_buffer`: Compares a global byte against the value 103 and branches if not equal; if equal, checks whether a global counter is zero, otherwise decrements it by one, then calls two subroutines to refill the bit buffer and write data to a DOS file before jumping back.
- `frag_cmpi_bne`: Short code fragment that compares a fixed memory address with 65, then branches if the last result was not zero.
- `frag_bsr_cmpi_bne_rts`: Short code fragment that calls another routine (2 times in a row), then compares a fixed memory address with 57, then branches if the last result was not zero, then calls another routine (2 times in a row), then compares a fixed memory address with 69, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_movea_move_clr`: Short code fragment that copies 800 to a0, then copies 736 to a1, then copies a0 to the memory at a1 (advancing a1), then clears d7, then clears d6.
- `count_newlines_in_text_buffer`: Reads bytes from the buffer pointed to by a0, incrementing a0 each iteration.
- `frag_clr_movea_move_addi_cmpi_bne_subi`: Short code fragment that clears d7, then copies 8992 to a0, then copies the memory at a0 (advancing a0) to d0, then adds 1 to d7, then compares d0 with 0, then branches if the last result was not zero, then subtracts 1 from d7, then copies d7 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 1005 to d2, then calls another routine, then copies 800 to d2, then calls another routine, then copies d0 to d6, then calls another routine, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies 1005 to d2, then calls another routine, then copies 8992 to d2, then calls another routine, then copies d0 to d6, then calls another routine, then returns.
- `call_open`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `write_buffer_to_dos_file`: Computes an address from a base at 736 bytes plus a global index times 4, reads two consecutive longs from that table to form a start pointer and end pointer, subtracts them to get a byte count, loads a file handle from a global at offset 294, and calls dos.Write through the library vector at offset 144 of the base in a6.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_write_2`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address.
- `call_open_2`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_close_2`: Wrapper that calls the dos library function Close and returns its result to the caller.

### Gold Hunter (1989)(O. Otterbach)(De).adf:1

- `initialize_game_and_run_title`: Reads CIAA_PRA to select an initial screen offset, then calls subroutines that zero memory blocks, write blitter data from a table, clamp coordinates, allocate chip-memory buffers, load level data files, open and read a score file, and copy a tile map.
- `initialize_game_state_and_enter_main_loop`: Clears a global counter, sets a mode flag to 1, copies chip memory base address a fixed address into a5, and copies a saved value from one global to another.
- `poll_input_and_run_countdowns`: Runs nested countdown loops (outer initialized to 65535, inner to 3) polling CIAA_SDR for specific key codes and JOY1DAT/CIAA_PRA for joystick input, calling sub-routines on matching events.
- `frag_move_bsr_jmp`: Short code fragment that copies a fixed memory address to d0, then copies 86 to d1, then calls another routine (3 times in a row), then jumps to another point in the code.
- `run_dual_countdown_gameplay_loop`: Initializes two independent countdown timers (set to 3 each, or one set to 3 when a global mode flag equals 2), then enters a loop that decrements and renders whichever timer is still active by calling scene initialization, blitter setup, and tile-map copy subroutines between polling the keyboard for an escape key and the joystick port for fire-button press.
- `initialize_gameplay_scene`: Clears multiple groups of global state variables, writes the value 32800 to the DMACON register at offset 150 from the custom chip base to enable DMA channels, then calls a long sequence of subroutines for map scanning, entity movement setup, blitter data preparation, and grid tile initialization.
- `run_main_game_loop_frame`: Calls a sequence of subroutines for entity updates, collision checks, and display rendering, then checks whether a global counter is zero or the CIAA serial data register equals 117 (the 'u' key) or a state flag equals one.
- `frag_bsr_movea_rts`: Short code fragment that calls another routine (2 times in a row), then copies an address to a5, then calls another routine (4 times in a row), then returns.
- `read_joystick_port_selection`: Reads the joystick port 1 data register and checks bits for fire button and left direction.
- `frag_movea_adda_bsr_move_rts`: Short code fragment that copies a fixed memory address to a1, then adds 13474 to a1, then calls another routine, then copies d4 to d0, then copies a fixed memory address to a1, then adds 14114 to a1, then calls another routine, then returns.
- `increment_first_animation_counter`: Clears d7, then checks a global mode variable.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `increment_second_animation_counter`: Clears d7, then checks a global mode variable.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `increment_third_animation_counter`: Clears d7, then checks a global mode variable.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `increment_fourth_animation_counter`: Clears d7, then checks a global mode variable.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_display_with_fixed_coordinates`: Divides a global value by 10 to compute two coordinate components, subtracts 10 from each, and stores the results into two separate global words.
- `run_main_game_input_loop`: Runs a persistent loop that initializes the display, converts a global counter into three decimal digit values stored in globals, reads the joystick data register to detect directional input, increments or decrements the counter when the right or left direction is active or when specific keyboard scan codes are pressed, and repeats until the stop key is detected via the CIA parallel register.
- `frag_movea_move_rts_2`: Short code fragment that copies 31262 to a0, then copies 1 to the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then copies 3 to the memory at an offset from a0, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 5859 to a fixed memory address, then copies 40 to a fixed memory address, then copies 48 to a fixed memory address, then copies 32769 to a fixed memory address, then copies 128 to a fixed memory address, then copies 47 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 10239 to a fixed memory address, then copies 400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 8192 to a fixed memory address, then copies 200 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 2 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 762 to a fixed memory address, then copies 600 to a fixed memory address, then copies 48 to a fixed memory address, then copies 32770 to a fixed memory address, then copies 256 to a fixed memory address, then copies 25 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 9500 to a fixed memory address, then copies 375 to a fixed memory address, then copies 32 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 800 to a fixed memory address (2 times in a row), then copies 20 to a fixed memory address, then copies 32772 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_cmpi_beq_subi_bne_move_btst`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_cmpi_beq_subi_bne_move_btst_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was not zero, then copies a fixed memory address to d0, then tests bit 8 of d0, then branches if the last result was zero.
- `frag_move_rts_6`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 4 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies 4526 to a0, then copies 58 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `zero_out_struct_array_blocks`: Loads a base pointer from a global, then zeroes five separate blocks of memory.
- `initialize_blitter_with_delay_loops`: Loops 10 times (offset stepping by 104 each iteration) calling two subroutines to set up blitter pointers, then executes nested delay loops of 20480 and 1 iterations before repeating until the offset reaches 1040.
- `validate_four_coordinate_pairs`: Loads a base coordinate pair from global variables into d0 and d1, then sequentially loads four different coordinate pairs from separate global variable groups into d2-d3, calling a validation subroutine for each pair, and finally calls another routine with just the base coordinates.
- `check_tile_type_flags`: Computes a pointer into a table of 80-byte entries using two index arguments, then checks the word at offset 162 and the word at offset 82 of that entry for values 10 or 11.
- `validate_proximity_coordinates`: Subtracts 145 from d2 and computes the absolute difference between that result and d0, exiting if the difference exceeds 7.
- `sort_high_score_table_entries`: Copies 48 longs from a source table to a destination table using a loop of 47 iterations.
- `fill_grid_entry_with_sentinel`: Computes an offset into a global grid table by multiplying a register value by 24, then writes the sentinel value -26 into all ten 16-bit slots of that entry.
- `handle_keyboard_scancode_buffer`: Reads the CIAA serial data register and checks for scancode 119 (release) or 125 (press).
- `copy_grid_data_blocks`: Loops 8 times reading a count from a table at a fixed address, writing a base value plus an offset into a global variable, then calls another routine to process each block.
- `convert_number_to_digits`: Reads a 32-bit value from a global variable, divides it by 100 to get the hundreds digit, then divides the remainder by 10 for the tens digit and uses the final remainder as the units digit.
- `write_blitter_data_with_multiplier_f`: Calls a synchronization routine, then loops 16 times reading three longs from a table at address 30526, scaling each by shifting left 4, dividing by 15, multiplying by 15 (the constant in d7), and shifting right 4, then packs the results into a word written to chip RAM at offset 384; includes nested delay loops between iterations.
- `write_blitter_data_with_increasing`: Calls a synchronization routine, then loops 16 times with a multiplier starting at 0 and incrementing by 1 each pass, reading three longs from a table at address 30526, scaling each through shift-divide-multiply-shift operations using the current multiplier, packing results into a word written to chip RAM at offset 384; includes nested delay loops.
- `frag_movea_move_clr_cmpi_bne_addi_dbra`: Short code fragment that copies a fixed memory address to a0, then copies 3080 to d7, then clears d0, then compares the memory at a0 (advancing a0) with 9, then branches if the last result was not zero, then adds 1 to d0, then loops back while counting down d7, then copies d0 to a fixed memory address, then returns.
- `scan_map_place_objects`: Scans a map array of 3080 word entries for sentinel values (100, 102, 103), replacing each found entry with zero and computing pixel coordinates by dividing the index by 80 and multiplying the quotient or remainder by 8, then storing the results into paired coordinate globals.
- `update_entity_one_movement_state`: Increments an animation counter modulo 16 and a secondary timer modulo 416, then applies accumulated velocity deltas to entity coordinates at offsets 26646 and 26650.
- `compute_entity_one_pathfinding`: Compares the x-coordinate of entity one (at offset 26778) against boundary thresholds derived from global coordinates at offsets 26634 and 26598, then calls multiple grid-check subroutines to test whether adjacent cells are blocked.
- `select_direction_for_entity_one`: Tests two global direction flags at offsets 26278 and 26282 against values 1 and -1 to select a movement offset stored in a global variable, choosing among 0, 416, 1248, or 832.
- `compute_delta_and_call_blitter_pair_two`: Subtracts two global coordinate values from another pair stored in globals to produce deltas in d6 and d7, computes a pointer into a table at base plus offset 4500 plus two additional global offsets, calls a blitter setup subroutine, then calls a second routine with channel identifier 2 and the same computed address.
- `update_entity_two_movement_state`: Updates entity two's position by adding its velocity components, decrements a movement timer, and increments animation counters.
- `compute_entity_two_pathfinding`: Compares the x-coordinate of entity two (at offset 26818) against boundary thresholds derived from global coordinates at offsets 26634 and 26598, then calls multiple grid-check subroutines to test whether adjacent cells are blocked.
- `select_direction_for_entity_two`: Tests two global direction flags at offsets 26318 and 26322 against values 1 and -1 to select a movement offset stored in a global variable, choosing among 0, 416, 1248, or 832.
- `compute_delta_and_call_blitter_pair_three`: Subtracts two global coordinate values from another pair stored in globals to produce deltas in d6 and d7, computes a pointer into a table at base plus offset 7168 plus two additional global offsets, calls a blitter setup subroutine, then calls a second routine with channel identifier 3 and the same computed address.
- `update_entity_three_movement_state`: Advances entity three's position by adding its velocity components, decrements a step counter, and when the counter reaches zero resets it to 8 and re-evaluates movement direction through collision checks against nearby entities and boundary thresholds.
- `compute_entity_three_pathfinding`: Compares the x-coordinate of entity three (at offset 26858) against boundary thresholds derived from global coordinates at offsets 26634 and 26598, then calls multiple grid-check subroutines to test whether adjacent cells are blocked.
- `select_direction_for_entity_three`: Tests two global direction flags at offsets 26358 and 26362 against values 1 and -1 to select a movement offset stored in a global variable, choosing among 0, 416, 1248, or 832.
- `compute_delta_and_call_blitter_pair_four`: Subtracts two global coordinate values from another pair stored in globals to produce deltas in d6 and d7, computes a pointer into a table at base plus offset 9900 plus two additional global offsets, calls a blitter setup subroutine, then calls a second routine with channel identifier 4 and the same computed address.
- `update_entity_four_movement`: Updates entity four's position by adding its velocity components, decrements a movement timer, and triggers boundary checks or collision detection against other entities when the timer expires.
- `compute_entity_four_pathfinding`: Compares the x-coordinate of entity four (at offset 26898) against boundary thresholds derived from global coordinates at offsets 26634 and 26598, then calls multiple grid-check subroutines to test whether adjacent cells are blocked.
- `select_direction_for_entity_four`: Tests two global direction flags at offsets 26398 and 26402 against values 1 and -1 to select a movement offset stored in a global variable, choosing among 0, 416, 1248, or 832.
- `compute_delta_and_call_blitter_pair_five`: Subtracts two global coordinate values from another pair stored in globals to produce deltas in d6 and d7, computes a pointer into a table at base plus offset 12600 plus two additional global offsets, calls a blitter setup subroutine, then calls a second routine with channel identifier 5 and the same computed address.
- `check_aligned_coordinate_proximity`: Clears a flag in d7, masks d2 and d3 to the nearest multiple of 16, and requires them equal.
- `check_aligned_coordinate_proximity_2`: Clears a flag in d7, masks d2 and d3 to the nearest multiple of 16, and requires them equal.
- `check_aligned_coordinate_proximity_tight`: Clears a flag in d7, masks d2 and d3 to the nearest multiple of 16, and requires them equal.
- `check_aligned_coordinate_proximity_3`: Clears a flag in d7, masks d2 and d3 to the nearest multiple of 16, and requires them equal.
- `search_grid_with_direction_fallbacks`: Clears a flag in d7, then tries up to three search attempts: first adjusts coordinates by adding 8 to d1 and subtracting 8 from d0, searches using table at 31124 with count 7; if the XOR of d7 with 1 is zero it exits, otherwise it shifts both coordinates down by 8 and searches table at 31140 with count 2, checking again before a final search with the shifted coordinates against the first table.
- `check_match_and_advance_counter`: Calls the grid search routine with a word pattern from a global variable and length 3, adjusting coordinates by subtracting 8 from d0.
- `clear_grid_cell_and_copy_entry`: Calls the grid search routine with a word pattern from a global variable and length 0, adjusting coordinates.
- `scan_leftward_for_word_pair`: Performs initial grid searches, then loops 9 times scanning leftward.
- `scan_rightward_for_word_pair`: Performs initial grid searches, then loops 9 times scanning rightward.
- `frag_move_movem_subi_bsr_rts`: Short code fragment that copies 31276 to d5, then copies 3 to d6, then saves registers on the stack, then subtracts 8 from d0, then subtracts 16 from d1, then calls another routine, then restores saved registers from the stack, then returns.
- `test_all_directions_for_blocked`: Calls the grid search routine eight times in sequence with various coordinate offsets and word patterns of lengths 3, 1, 7, and 2 to test multiple directions around a position.
- `set_grid_cell_and_copy_entry`: Calls the grid search routine with a word pattern from a global variable and length 1, adjusting coordinates.
- `check_two_adjacent_grid_cells`: Calls the grid search routine twice in sequence.
- `test_directions_for_blocked_path`: Clears a result flag, then calls a grid search routine up to four times with different coordinate offsets and table pointers (word counts 3, 7, 7, and 2).
- `check_diagonal_right_grid_cells`: Calls the grid search routine twice using a word pattern from a global variable with length 3.
- `check_far_right_diagonal_cells`: Calls the grid search routine twice using a word pattern from a global variable with length 3.
- `search_grid_for_matching_word`: Saves registers, converts two coordinate values in d0 and d1 by subtracting offsets then dividing by 8, computes a linear index multiplied by 80 into a global table base.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compute_grid_table_address`: Saves registers d0 through d6, subtracts offsets from d0 and d1, divides each by 8, multiplies the row index by 80, sums them into a linear offset, adds it to a global table base pointer in a0, stores the result in d4, clears a flag in d7, restores registers, and returns.
- `frag_movem_clr_movea_move_cmp_beq_dbra`: Short code fragment that saves registers on the stack, then clears d7, then copies d5 to a1, then copies the memory at a1 (advancing a1) to d1, then compares d2 with d1, then branches if the last result was zero, then loops back while counting down d6, then jumps to another point in the code, then copies 1 to d7.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `decompose_counter_write_digit_pairs`: Reads a global counter at offset 30970 and returns immediately if it matches the previously stored value at offset 30958.
- `decompose_number_into_digits`: Takes a 32-bit value in d7 and repeatedly divides by powers of ten (an address, 10000, 1000, 100, 10, 1) to extract each decimal digit, pushing them onto the stack.
- `render_difference_as_three_digits`: Computes the difference between two global coordinate values, divides by 100 then 10 to extract up to three decimal digits into d1, d2, and d3.
- `render_single_value_as_digits`: Reads a single global index value, doubles it, and calls a grid-copy routine twice to write the corresponding digit pair into two display buffer locations at different offsets within a global table.
- `render_value_as_three_digits`: Reads a global value, divides by 100 then 10 to extract up to three decimal digits into d1, d2, and d3.
- `frag_addi_andi_bne_cmpi_beq_move_rts`: Short code fragment that adds 1 to a fixed memory address, then masks a fixed memory address with 7, then branches if the last result was not zero, then compares a fixed memory address with 14, then branches if the last result was zero, then compares a fixed memory address with an address, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `copy_tiles_and_set_flag`: Checks that a global state variable is not already 1 and that two global coordinate values are equal.
- `update_timed_object_countdowns`: Increments a global byte counter masked to 8 bits; when it wraps to zero, iterates over a linked list of objects.
- `frag_adda_cmpi_bne_rts`: Short code fragment that adds 16 to a0, then compares d7 with 0, then branches if the last result was not zero, then returns.
- `copy_grid_entry_to_interleaved_planes`: Multiplies an index in d0 by 80 to offset into a global table, then copies 32 consecutive 16-bit words from that entry into four separate output buffers pointed to by a1, a2, a3, and a4.
- `copy_grid_entry_to_single_plane`: Multiplies an index in d0 by 80 to offset into a global table pointer, then copies 8 consecutive 16-bit words from that entry into the buffer at a1 with each word spaced 80 bytes apart.
- `copy_inverted_grid_entry_to_plane`: Multiplies an index in d0 by 80 to offset into a global table pointer, then copies 8 consecutive 16-bit words from that entry into the buffer at a1 with each word spaced 80 bytes apart, bitwise-inverting each word with an XOR against all-ones before storing.
- `check_object_collisions_and_trigger_event`: Reads the CIAA parallel register for joystick fire-button state, decrements a global countdown timer, and when it reaches zero checks multiple object pairs for collision using coordinate-distance matching against two sprite tables.
- `initialize_animation_sequence_state`: Checks whether a word at offset 322 of a structure equals 10 and another word at offset 242 matches one of several specific values (9, 16, 17, 18, 27, 28, or 0).
- `allocate_event_slot_and_notify`: Scans forward through a linked list of 16-byte entries pointed to by a0 until it finds one whose first long is zero.
- `clear_grid_cells_and_advance_counter`: Computes a grid index from two global coordinate values, checks whether the word at offset 242 of the resulting entry equals 9, and if so clears that field to zero.
- `frag_addi_andi_bne_cmpi_move_rts`: Short code fragment that adds 1 to a fixed memory address, then masks a fixed memory address with 15, then branches if the last result was not zero, then adds 104 to a fixed memory address, then compares a fixed memory address with 624, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `clamp_coordinate_and_compute_offset`: Clamps the value in d0 into the range 0 to 462 (334 decimal), computing a clamped result stored in d6 with an added base of 160 written to a global variable, and a separate index in d3 that is zero when the input is below 128 or above 334, otherwise the input minus 128.
- `clamp_coordinate_and_store_offset`: Clamps the value in d1 into the range 0 to 499 (499), computing a clamped offset stored in d4 and a base offset stored in a global variable at offset 30950 by adding 40.
- `set_up_blitter_display_pass`: Saves d6 and d7 into global variables, then computes a chip-memory address from a global base plus two offset globals.
- `check_object_collisions_at_offsets`: Calls a coordinate-match check four times using pairs of global coordinate values; if any returns 1 in d7 it exits.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `check_coordinate_and_distance_match`: Adds 152 to a global value, masks both it and d2 to the nearest 16, and compares them.
- `check_object_collisions_reverse`: Saves d0 and d1 on the stack, then calls an object-search routine three times with the current position offset by negative 8, positive 8, and negative 8 again, using different identifier tables and counts.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `check_column_alignment_condition`: Saves d0 and d1, reads two global coordinate values, adds 16 to the first and 8 to the second, then masks the result with 15.
- `conditionally_search_objects_below_offset`: Reads two coordinate values from global variables, subtracting 16 from the first and adding 8 to the second, then masks the adjusted first value with 15.
- `frag_movem_clr_move_addi_bsr_rts`: Short code fragment that saves registers on the stack, then clears d7, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then adds 16 to d1, then copies 31276 to d5, then copies 3 to d6, then calls another routine, then restores saved registers from the stack, then returns.
- `search_objects_then_fallback_identifier`: Reads two coordinate values from global variables, subtracting 9 from the second, loads a table pointer into d5 with d6 set to 3, and calls another routine to search an object list.
- `search_object_list_for_identifier`: Computes an index into a global table of 80-byte entries using two coordinate inputs, then loops over a word list pointed to by a5 comparing each entry against the 16-bit value at offset 162 of the selected record.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `search_object_list_multiple_fields`: Computes an index into a global table of 80-byte entries from two coordinate inputs and compares each word in a list against four different 16-bit fields at offsets 162, 82, 2, and optionally 242 (when the low nibble of d1 minus 8 is 10 or more).
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `search_object_list_aligned_only`: Checks whether the low two bits of d1 are zero; if not, skips directly to another routine.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_joystick_movement_and_collisions`: Clears a movement flag, performs three object-search calls against two different lookup tables at the current position and nearby offsets, exiting early if any search returns 1.
- `allocate_buffers_init_display`: Allocates chip memory for multiple game data buffers via AllocMem, opens graphics.library and dos.library, loads level data files into those buffers through a helper that copies segments, then programs the Amiga custom registers for a 32-color lores display mode with two bitplane DMA channels enabled.
- `reset_coppper_dma_and_close_libraries`: Writes a global value to the COP1LCH register, clears COPJMP1, sets DMACON to enable DMA channels with value 33248, then calls CloseLibrary on two global library pointers in sequence.
- `copy_four_grid_data_blocks`: Calls a grid-copy subroutine four times in sequence, each time loading a different global base pointer, adding a distinct offset (322, 402, 424, or 350), advancing the source pointer by 2, selecting a different destination table address, and passing iteration counts of 12, 8, 7, and 4 respectively.
- `copy_grid_pairs_to_planes`: Loops over d7+1 iterations, reading two consecutive 16-bit words from the source buffer in a0 each pass.
- `copy_grid_entries_with_sentinel`: Loops over d7+1 iterations, reading two consecutive words from the source buffer in a0.
- `load_and_duplicate_level_data`: Opens and reads multiple data files (BLOCKS.D, COLORS.D, SCENERY.D) into separate memory buffers via file I/O helpers, then copies 2600 bytes from the scenery buffer to three additional offset regions within the same buffer.
- `open_and_read_scene_file`: Attempts to open a file using a filename string from a global buffer with mode 1005, reads into a global memory pointer, and closes the file.
- `open_read_score_file_with_delay`: Opens a file named SCORE with mode 1005, reads 4526 bytes into memory, and closes it.
- `lock_check_and_write_score_file`: Calls Lock on the default drive path, then Info to retrieve disk information.
- `scan_grid_for_tile_types_and_copy`: Performs two nested loops over a 74-by-39 grid (row counter in d7 from 74 down to 0, column counter in d6 from 39 down to 0), reading tile values from a global grid table.
- `scan_grid_copying_tiles_by_type`: Performs three sequential nested loops over a 74-by-39 grid (rows in d7 from 74 to 0, columns in d6 from 39 to 0), reading tile values from a global grid table.
- `frag_movem_addi_tst_bmi_cmpi_bhi`: Short code fragment that saves registers on the stack, then adds 24 to d7, then tests d6, then branches if the last result was negative, then tests d7, then branches if the last result was negative, then compares d6 with 500, then branches if the comparison was higher (unsigned), then compares d7 with 500, then branches if the comparison was higher (unsigned).
- `pack_coordinates_into_word`: Combines two coordinate values from d6 and d7 into a single packed word stored at the address in a3.
- `write_blitter_channel_pair`: Computes a byte offset from d0 by shifting it left 2 and adds the constant 288 to form a base value, then writes four 16-bit words through the pointer in a0: the base value, the high word of d1, the base plus 2, and the low word of d1.
- `build_display_list_entries`: Waits until bit 15 of the vertical horizontal position register at offset six in chip memory is set, then writes a display list into a buffer at offset one hundred twelve from a global pointer.
- `build_multi_segment_blit_list`: Waits until bit 15 of the VHPOSR register is set, then writes a long display command list into a buffer at a global pointer plus offset 64.
- `clear_and_copy_tile_map`: Clears two 4000-entry lookup tables to -1, computes row and column offsets stored in globals, then copies a 74-by-39 grid of 32-word tile rows from a source array into four interleaved destination buffers using an 80-byte stride per row.
- `call_open_3`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_close_3`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_read_3`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write_3`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `frag_movea_move_dbra_rts_2`: Short code fragment that copies 26202 to a0, then copies 1080 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then copies 8 to a fixed memory address (4 times in a row), then returns.

### Gold Hunter (1989)(O. Otterbach)(De).adf:2

- `initialize_game_and_wait_for_key`: Calls a sequence of initialization subroutines to set up graphics, load data, and draw screen elements including border decorations.
- `handle_joystick_direction_input`: Reads the keyboard serial register and compares it against four values (99, 97, 103, 101).
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares a fixed memory address with 95, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns, then compares a fixed memory address with 93, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `toggle_direction_with_rect_fill`: Reads the keyboard serial register and checks for values 253 or 251.
- `process_touchscreen_region_presses`: Reads two 16-bit coordinates from offset 16 and 18 of a structure pointed to by a global pointer, then tests them against multiple rectangular screen regions using bounding-box comparisons.
- `initialize_buffer_and_check_hit_regions`: Clears a 6162-byte buffer pointed to by a global pointer with zeros, then writes word values (12, 13) at spaced offsets starting at byte 5986 and word values (10, 11) at two sets of spaced offsets.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `display_three_digit_counter_value`: Reads a 16-bit global counter, divides by 100 to get the hundreds digit, then divides the remainder by 10 for the tens digit and uses the final remainder for the units digit.
- `call_print_i_text`: Library stub: loads its arguments and the intuition library base, calls PrintIText and returns its result to the caller.
- `call_print_i_text_2`: Library stub: loads its arguments and the intuition library base, calls PrintIText and returns its result to the caller.
- `call_print_i_text_3`: Library stub: loads its arguments and the intuition library base, calls PrintIText and returns its result to the caller.
- `draw_screen_border_elements`: Draws the screen border and title-screen decorations by calling helper routines to set pen colors, fill rectangles, draw lines at hardcoded pixel coordinates, and place text strings from a table of message pointers referenced in the data section.
- `frag_move_bsr_addi_dbra_rts`: Short code fragment that copies 6640 to d1, then copies 19 to d6, then calls another routine, then adds 1 to d0, then adds 2 to d1, then loops back while counting down d6, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then does the same 3 steps again, then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then does the same 3 steps again, then returns.
- `call_set_a_pen`: Library stub: loads its arguments and the graphics library base, calls SetAPen and returns its result to the caller.
- `call_rect_fill`: Library stub: loads its arguments and the graphics library base, calls RectFill and returns its result to the caller.
- `draw_line_on_raster`: Loads the graphics library base from a global pointer, retrieves the current DrawProvisions structure from offset 32 of another global structure, calls the Move method to position the raster at coordinates in d0 and d1, then calls the Draw method to draw a line to the endpoint in d2 and d3.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `call_old_open_library_2`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `call_old_open_library_3`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_close_library_2`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_close_library_3`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `call_open_screen`: Library stub: loads its arguments and the intuition library base, calls OpenScreen and returns its result to the caller.
- `call_close_screen`: Wrapper that calls the intuition library function CloseScreen and returns its result to the caller.
- `call_open_window`: Library stub: loads its arguments and the intuition library base, calls OpenWindow and returns its result to the caller.
- `call_close_window`: Wrapper that calls the intuition library function CloseWindow and returns its result to the caller.
- `frag_movea_move_jsr_addi_rts`: Short code fragment that copies a fixed memory address to a6, then copies 65536 to d0, then copies 0 to d1, then calls another routine, then copies d0 to a fixed memory address, then adds 40960 to d0, then copies d0 to a fixed memory address, then returns.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `load_palette_colors_from_table`: Loops 32 times, reading three consecutive longwords (red, green, blue) from a global color table at each iteration.
- `read_blocks_and_colors_files`: Opens a file referenced by a filename string at one global address with access mode 1005, reads its contents into a buffer whose size is stored in another global, then closes the file.
- `frag_move_bsr_beq_rts`: Short code fragment that copies 1005 to d2, then copies 7205 to d1, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to d2, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_beq_rts_2`: Short code fragment that copies 1006 to d2, then copies 7205 to d1, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to d2, then copies 6162 to d3, then calls another routine (2 times in a row), then returns.
- `call_write_4`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_read_4`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_open_4`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_close_4`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `copy_tile_block_to_buffers`: Computes source and destination offsets from two index arguments (D0 and D1) using alignment arithmetic with a stride of 80 bytes, then copies a grid of 16 rows by 20 columns of word data from a source tile table into four interleaved destination buffers stored in a level structure.
- `scatter_word_data_to_strided_buffers`: Stores the index from d1 into a global variable, then copies 32 consecutive 16-bit words from a source buffer (indexed by d0 multiplied by 80) into five destination buffers loaded from offsets 192 through 208 of a structure pointed to by a global pointer.

### Gold Hunter (1989)(O. Otterbach)(De).adf:3

- `initialize_game_and_run_main_loop`: Initializes chip memory base pointer at a fixed address, copies a global pointer value, clears a counter, allocates buffers, loads score data, and initializes display structures.
- `initialize_game_state_and_run_loop`: Clears a global counter, sets a state flag to one, copies a level pointer to an active pointer, then calls subroutines to load data and set up blitter parameters using a global value decremented by one and doubled as an offset added to two constants (29 and 30).
- `poll_input_and_dispatch_gameplay`: Runs nested loops (outer counter of 65535, inner counter of 3) that poll CIAA_SDR for specific key codes and JOY1DAT/CIAA_PRA for joystick and fire button input, dispatching to sub-routines based on the detected input.
- `frag_move_bsr_jmp_2`: Short code fragment that copies a fixed memory address to d0, then copies 86 to d1, then calls another routine (3 times in a row), then jumps to another point in the code.
- `run_dual_countdown_gameplay_loop_2`: Initializes two countdown timers (both set to 3, with a third global also set to 3 if that global equals 2), then enters a main loop that decrements each timer while polling CIAA_PRA for joystick fire and CIAA_SDR for keyboard input.
- `initialize_second_scene_state`: Clears multiple groups of global state variables at different base offsets than a similar initialization routine, writes the value 32800 to the DMACON register at offset 150 from the custom chip base to enable DMA channels, then calls subroutines for map scanning, entity setup, blitter configuration, and grid tile loading.
- `run_frame_update_and_wait`: Calls a sequence of subroutines for entity updates, collision checks, and display rendering, then checks whether a global counter is zero or reads the CIAA parallel register; if the counter is nonzero it waits in a loop until the keyboard serial data register equals 117 or another global flag becomes 1.
- `frag_bsr_movea_rts_2`: Short code fragment that calls another routine (2 times in a row), then copies an address to a5, then calls another routine (4 times in a row), then returns.
- `read_joystick_and_set_direction`: Reads the JOY1DAT register and tests bits 1, 9, and 0 to determine a directional state.
- `frag_movea_adda_bsr_move_rts_2`: Short code fragment that copies a fixed memory address to a1, then adds 13474 to a1, then calls another routine, then copies d4 to d0, then copies a fixed memory address to a1, then adds 14114 to a1, then calls another routine, then returns.
- `increment_counter_at_offset_7b3e`: Clears d7, then checks a global mode variable: if it equals 3 the routine jumps to another routine without incrementing.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `increment_counter_at_offset_7b42`: Clears d7, then checks a global mode variable: if it equals 3 the routine jumps to another routine without incrementing.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `increment_counter_at_offset_7b46`: Clears d7, then checks a global mode variable: if it equals 3 the routine jumps to another routine without incrementing.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `increment_counter_at_offset_7b4a`: Clears d7, then checks a global mode variable: if it equals 3 the routine jumps to another routine without incrementing.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_screen_with_coordinate_split`: Divides a value in d7 by 10, stores the quotient and remainder (each offset by negative 10) into two consecutive words at a global address, copies one global to another, calls several subroutines including blitter setup and display initialization, zeroes a global flag, then performs two data-copy operations using different source addresses and destination buffers before calling a final routine.
- `adjust_counter_with_joystick`: Loops while waiting for input, reading JOY1DAT and CIAA_SDR to increment or decrement a global counter (clamped between 0 and 999), then converts the counter into three BCD-like digit values stored at consecutive word globals.
- `frag_movea_move_rts_3`: Short code fragment that copies 31198 to a0, then copies 1 to the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then copies 3 to the memory at an offset from a0, then returns.
- `start_audio_dma_channel_zero`: Disables audio DMA channel 0 by writing 1 to DMACON, loads a length from a global variable into AUD0LCH, sets AUD0LEN to 5859, AUD0PER to 40, and AUD0VOL to 48.
- `frag_move_rts_7`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 10239 to a fixed memory address, then copies 400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `wait_and_restart_audio_dma_zero`: Polls the INTREQR register in a loop until bit 7 (audio DMA) is set, then disables audio DMA channel 0 by writing 1 to DMACON. It loads a length from a global variable into AUD0LCH, sets AUD0LEN to 8192, AUD0PER to 200, and AUD0VOL to 64, then re-enables DMA with bit 15 set.
- `start_audio_dma_channel_one`: Disables audio DMA channel 1 by writing 2 to DMACON, loads a length from a global variable into AUD1LCH, sets AUD1LEN to 762, AUD1PER to 600, and AUD1VOL to 48.
- `frag_move_rts_8`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 9500 to a fixed memory address, then copies 375 to a fixed memory address, then copies 32 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `start_audio_dma_channel_two_once`: Checks a global flag at offset 78FA; if it already equals 1 the routine returns immediately.
- `decrement_count_check_bit7`: Decrements a 32-bit global counter by one, then reads the interrupt request register and tests bit 7; if bit 7 is clear it branches to another routine, otherwise it returns.
- `frag_move_rts_9`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `decrement_counter_check_bit_eight`: Decrements a 32-bit global counter by one and, if it is not yet zero, returns.
- `frag_move_rts_10`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies 4 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_movea_move_dbra_rts_3`: Short code fragment that copies 4526 to a0, then copies 58 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `zero_out_entity_structure_arrays`: Loads a base pointer from a global variable and zeroes longword entries at stride 104 bytes across five sections: the first section clears 42 entries, then four subsequent sections each clear 24 entries at offsets 4500, 7200, 9888, and 12624 from the base.
- `fill_blitter_rows_in_outer_loop`: Loops with an index in d5 starting at 0 and incrementing by 104 until it reaches 1040.
- `check_four_adjacent_tile_pairs`: Loads two coordinate values from global variables and calls a tile-checking routine four times with different target coordinate pairs from separate global offsets, then calls one final routine with only the base coordinates before returning.
- `check_tile_types_and_set_collision_flag`: Computes a pointer into an entity table using two input coordinates in d0 and d1, each shifted right by 3 and combined with a stride of 80 bytes.
- `test_proximity_and_set_collision_flag`: Compares the horizontal distance in d0 against a threshold of 7 after subtracting an offset from d2; if the absolute distance exceeds 7, it exits.
- `copy_sorted_entry_table_with_threshold`: Copies 48 longwords from one global array to another in a loop, then iterates over eight 24-byte entries comparing each first longword against a global threshold; if the value is below the threshold it writes the threshold into the destination before copying all six longwords of that entry, otherwise it copies directly.
- `reset_grid_entry_and_read`: Computes an offset into a grid data table by multiplying d3 by 24, fills ten consecutive 16-bit words at that offset with -26 as a sentinel value, then calls another routine to copy grid data blocks.
- `handle_keyboard_scancode_buffer_2`: Reads the CIAA serial data register for scancodes; on release (119) it returns, on press (125) it either writes a sentinel word into a buffer at index d7 or searches a 27-entry table of 8-byte records for a matching scancode and stores the corresponding value from offset 6 into the buffer.
- `copy_two_sets_of_table_entries`: Loops 8 times reading longword entries from a table at address 4526, storing each into a global variable offset by the loop counter added to 4440, then calls a copy routine.
- `convert_number_to_three_digit_ascii`: Reads a value from a global variable, divides by 100 to get the hundreds digit, takes the remainder and divides by 10 for the tens digit, then uses the final remainder as the ones digit.
- `write_copper_color_table_pass_fifteen`: Calls another routine to set up registers, then loops 16 times writing a single 16-bit color value into copper list memory at offset 384 from the chip base address; each pass reads 32 entries of 12 bytes from a global table, scales RGB components by dividing by 15 and multiplying by 15 (the outer counter), and inserts delay loops between writes.
- `write_copper_color_table_gradient`: Calls another routine to set up registers, then loops 16 times writing a 16-bit color value into copper list memory at offset 384 from the chip base; each pass reads 32 entries of 12 bytes from a global table and scales RGB components by dividing by 15 then multiplying by the current iteration counter (0 through 15), producing a brightness gradient across passes.
- `count_entries_with_type_nine`: Loads a pointer from a global variable and iterates through 3080 word-sized entries.
- `scan_map_place_objects_2`: Scans a 3080-word map table for sentinel values (101, 102, 103) and up to four occurrences of value 102, converting each found position into pixel coordinates by dividing the word index by 80 for the row and taking the remainder as the column, then scaling both by 8 with per-slot offsets.
- `update_entity_one_movement_state_2`: Updates entity one's position by adding its velocity components (at offsets 26726 and 26730) to its coordinates, decrements a movement timer at offset 26734, and when the timer reaches zero resets it to eight and attempts pathfinding via multiple grid-proximity and direction-checking subroutines.
- `evaluate_entity_one_pathfinding`: Tests the x-coordinate of entity one against a boundary derived from a global value plus 44 masked to 8, then calls direction-selection and grid-proximity routines for three other entities.
- `select_direction_for_entity_one_2`: Tests two global direction variables for values of 1 or -1.
- `compute_delta_and_validate_blitter`: Subtracts two global coordinate values from another pair to produce deltas in d6 and d7, then loads a table pointer from a global base plus offset 4500 and adds two global offset values.
- `update_entity_two_movement_state_2`: Advances entity two's position by adding its velocity offsets (from globals at 26638 and 26642) to its coordinates, decrements a countdown timer, and when the timer reaches zero resets it to eight and attempts pathfinding via grid collision checks against three nearby entities.
- `evaluate_entity_two_pathfinding`: Mirrors the entity-one pathfinding logic but operates on entity two, using its x-coordinate at offset 6690 against the same boundary (global plus 44 masked to 8).
- `select_sprite_frame_by_direction`: Reads a direction state from one global variable and another from a second global, then selects a sprite frame offset (from values 0, 416, 672, 1250, or 1632) into a third global based on which direction is active.
- `render_entity_two_viewport`: Computes the delta between an entity's coordinates and a camera position, builds a pointer into a tile table at base offset 7200 plus two scroll offsets, calls a coordinate validator, then calls a blitter writer with index 3 using the same base and scroll values to draw entity two.
- `update_entity_three_movement_state_2`: Advances entity three's position by adding its velocity components (at offsets 26806 and 26810) to its coordinates (at offsets 26790 and 26794), decrements a movement timer, and increments animation counters.
- `evaluate_entity_three_pathfinding`: Mirrors the entity-one pathfinding logic but operates on entity three, using its x-coordinate at offset 6698 against the same boundary (global plus 44 masked to 8).
- `select_entity_two_scroll_offset`: Tests direction flags at two global variables for values of 1 or -1; based on which matches, stores a precomputed scroll offset (0, 416, 1664, 1248, or 832) into a global variable, optionally calling a grid search routine with entity coordinates to confirm and adjust the offset.
- `render_entity_three_viewport`: Computes the delta between an entity's coordinates and a camera position, builds a pointer into a tile table at base offset 9900 plus two scroll offsets, calls a coordinate validator, then calls a blitter writer with index 4 using the same base and scroll values to draw entity three.
- `update_entity_four_movement_state`: Advances entity four's movement by applying stored velocity deltas to its position, decrementing a step counter, and cycling animation timers.
- `evaluate_entity_four_pathfinding`: Mirrors the entity-one pathfinding logic but operates on entity four, using its x-coordinate at offset 6706 against the same boundary (global plus 44 masked to 8).
- `select_directional_offset_by_state`: Tests two global state variables for values 1 or -1 and sets a global offset variable to one of four constants (0, 416, 768, 1216, 1664, 2080) depending on which condition matches.
- `render_entity_four_viewport`: Computes the delta between an entity's coordinates and a camera position, builds a pointer into a tile table at base offset 12600 plus two scroll offsets, calls a coordinate validator, then calls a blitter writer with index 5 using the same base and scroll values to draw entity four.
- `validate_forward_distance_bounds`: Clears a flag register, masks two coordinate values in d2 and d3 to the nearest 16 by clearing the low nibble, and checks they are equal.
- `validate_reverse_distance_bounds`: Clears a flag register, masks two coordinate values in d2 and d3 to the nearest 16 by clearing the low nibble, and checks they are equal.
- `validate_forward_proximity_threshold`: Clears a flag register, masks two coordinate values in d2 and d3 to the nearest 16 by clearing the low nibble, and checks they are equal.
- `validate_reverse_proximity_threshold`: Clears a flag register, masks two coordinate values in d2 and d3 to the nearest 16 by clearing the low nibble, and checks they are equal.
- `test_three_adjacent_grid_cells`: Calls a grid-search routine up to three times with coordinate offsets of minus 8 in d0 and plus or minus 8 in d1, using different table pointers and counts each time; stops early if the search result flag equals 1 after the first or second call, otherwise falls through to the third call and returns.
- `check_single_cell_and_advance_pointer`: Calls a grid-search routine with coordinates decremented by 8 in d0 using a table pointer and count of 3; if the result flag equals 1, it loads two coordinate values from global variables into d0 and d1 and adds 30 to a global pointer variable before returning.
- `clear_grid_cell_and_copy_block`: Calls a grid-search routine with offset coordinates; if the result flag equals 1, it computes a row-major address into a tile table by dividing adjusted coordinates by 8 and multiplying by 80, zeroes a word at offset 242 of that entry, then computes a second table address and calls a copy routine to transfer data from one grid region to another.
- `scan_nine_cells_leftward`: After two initial grid-search checks fail, it computes two grid-table addresses with coordinates offset by minus 16 in d0 and minus 16 in d1, then loops 9 times reading words from each address (decrementing pointers by 2 each iteration) and calling a comparison routine; exits early if either search returns flag 1 or if the x-coordinate reaches 144, otherwise clears the result flag.
- `scan_nine_cells_rightward`: After two initial grid-search checks fail, it computes two grid-table addresses with coordinates offset by plus 16 in d0 and minus 16 in d1, then loops 9 times reading words from each address (incrementing pointers by 2 each iteration) and calling a comparison routine; exits early if either search returns flag 1 or if the x-coordinate reaches 768, otherwise clears the result flag.
- `frag_move_movem_subi_bsr_rts_2`: Short code fragment that copies 31212 to d5, then copies 3 to d6, then saves registers on the stack, then subtracts 8 from d0, then subtracts 16 from d1, then calls another routine, then restores saved registers from the stack, then returns.
- `check_multiple_directions_for_blocked`: Calls a grid-search routine up to eight times with various coordinate offsets and different table pointers to test directions around the current position; if any search returns flag 1 it jumps to an exit that clears d0 and sets d1 to 8, otherwise after all checks pass it sets d7 to 0, d0 to 1, and d1 to 8 before returning.
- `check_grid_match_and_copy_tile`: Calls a grid search routine with adjusted coordinates, then if the result flag is set and a condition value equals 1, converts pixel coordinates to a grid index using offsets and division by 8, checks a word at offset 242 of the grid entry for zero, writes 9 to that word, computes a second grid entry address, and calls a copy routine with tile type 9.
- `probe_three_adjacent_grid_cells`: Calls a grid search routine up to three times with different coordinate offsets from d0 and d1, using a global table pointer and count of 3 for the first probe, then toggling a result flag with eori; if the first probe fails it tries two more positions with a second global table and count of 7, stopping early when the result flag becomes 1.
- `test_directions_for_obstruction`: Clears a result flag, then sequentially tries up to three grid-search probes with different coordinate offsets and pattern table pointers (lengths 3, 7, and 2).
- `probe_two_diagonal_grid_cells`: Calls a grid search routine twice using a global table pointer with count 3: first at coordinates d0+8 and d1+8, then if the result flag is not set, at d0 unchanged and d1-8, returning after the second call.
- `probe_offset_and_reverse_grid_cells`: Calls a grid search routine twice using a global table pointer with count 3: first at coordinates d0-20 and d1+8, then if the result flag is not set, at d0 unchanged and d1-8, returning after the second call.
- `search_grid_for_matching_entry`: Saves registers, converts two coordinate inputs in d0 and d1 into an index into a global table via a base pointer, then loops over entries comparing a 16-bit word from the table against successive words read through a pointer in a5.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compute_grid_entry_address`: Saves registers d0 through d6, converts two coordinate inputs in d0 and d1 into an offset by subtracting fixed constants, shifting right by 3, masking, multiplying by 80, and adding to a global base table pointer loaded into a0.
- `frag_movem_clr_movea_move_cmp_beq_dbra_2`: Short code fragment that saves registers on the stack, then clears d7, then copies d5 to a1, then copies the memory at a1 (advancing a1) to d1, then compares d2 with d1, then branches if the last result was zero, then loops back while counting down d6, then jumps to another point in the code, then copies 1 to d7.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `decompose_counter_into_digit_display`: Reads a global 32-bit counter value, skips if unchanged from the previously stored value, then decomposes it into seven decimal digits by repeated division by 1000, 100, 10, and 10 again using divu, storing each digit on the stack; restores digits d1 through d7 and calls a display routine twice for each digit to write them at two different offsets in a global structure.
- `decompose_value_into_grid_tile_copies`: Takes a 32-bit value in d7, decomposes it into seven decimal digits by repeated division by 1000, 100, 10, and 10 using divu, then calls a copy routine twice for each digit to write tile data at two sets of offsets (spaced 6 bytes apart starting from offset 12, and spaced 6 bytes apart starting from offset 652) within a global grid table.
- `display_three_digit_difference_value`: Reads two global values at offsets 26162 and 26166, subtracts the first from the second, divides the signed result by 100 then by 10 to extract three decimal digits into d1, d2, and d3, then calls a display routine twice for each digit at offsets 434/1074, 436/1076, and 438/1078 within a global structure.
- `render_single_value_as_two_tiles`: Reads a global value at offset 30902, doubles it, adds 27 to form an index, then calls a display routine twice: once with the base index into a buffer at offset 358 of a global table, and once with index+1 into a buffer at offset 998.
- `display_three_digit_value_as_tiles`: Reads a global signed value at offset 30910, divides by 100 then by 10 to extract three decimal digits into d1, d2, and d3, then calls a display routine twice for each digit at offsets 414/1054, 416/1056, and 418/1058 within a global structure.
- `increment_counter_check_boundary`: Increments a global byte at offset 26410 by 1, masks it with 7 to keep it in range 0 to 7.
- `copy_tile_data_on_match`: Checks that a global state variable is not already 1 and that two coordinate globals are equal; if so, copies three 16-bit words from one global table to another using a counted loop, calls a refresh routine, then sets the state variable to 1.
- `periodic_update_active_entries`: Increments a global byte counter and returns unless it wraps to zero.
- `frag_adda_cmpi_bne_rts_2`: Short code fragment that adds 16 to a0, then compares d7 with 0, then branches if the last result was not zero, then returns.
- `copy_grid_row_block_spread`: Multiplies an index in d0 by 80 to offset into a global table via a base pointer in a6, then copies 32 consecutive 16-bit words from that source into four destination buffers pointed to by a1, a2, a3, and a4.
- `copy_single_grid_row_block`: Multiplies an index in d0 by 80 to offset into a global table via a base pointer in a6, then copies 8 consecutive 16-bit words from that source into the destination buffer pointed to by a1 at 80-byte intervals.
- `copy_inverted_grid_row_block`: Multiplies an index in d0 by 80 to offset into a global table via a base pointer in a6, then copies 8 consecutive 16-bit words from that source into the destination buffer pointed to by a1 at 80-byte intervals, bitwise-inverting each word with an exclusive-or against all-ones before storing.
- `check_fire_button_trigger`: Reads the CIAA_PRA register to check if a fire button is pressed, decrements a global cooldown counter, then tests multiple coordinate pairs against collision routines; on a successful match it sets animation state values in an object structure at offsets 322 and 402, clears a grid of entries, allocates an event slot with type 4, and resets the cooldown to 22.
- `check_state_and_spawn_event`: Computes a grid index from two global coordinate values, looks up the corresponding entry in a table via a pointer in a global, and checks whether the word at offset 322 equals 10.
- `allocate_event_slot_and_notify_2`: Scans forward through a linked list of 16-byte entries pointed to by a0 until it finds one whose first long is zero, then writes 1 at offset 0, the value of a4 at offset 4, the value of a5 at offset 8, and 4 at offset 12.
- `clear_tile_column_on_condition`: Computes a tile index from two global coordinate values and checks whether the word at offset 242 of the corresponding entry in a table equals 9.
- `increment_frame_and_scroll_counters`: Increments a global byte at offset 26178 masked to 4 bits, and when it wraps to zero increments a global longword at offset 26170 by 104; if that counter reaches 624 it is reset to zero.
- `clamp_coordinate_and_compute_offset_2`: Clamps the coordinate in d0 to the range 0 through 499 by comparing against thresholds 128 and 462, computing a clamped value in d3 and storing an adjusted offset into a global variable.
- `clamp_coordinate_and_store_offset_2`: Takes a value in d1 and clamps it: if below 79 it is used directly with an offset of 40 added to a global variable; if between 79 and 504 the global is set to 119 and the difference from 79 is stored as an index; if above 504 the global is set to the value minus 377 and the index is fixed at 409.
- `validate_blitter_coordinates_and_fall_2`: Saves d6 and d7 into global variables, computes a chip-memory address from a base pointer plus two offset globals, subtracts 16 from d6 and calls a validation routine that checks for negative or out-of-range values.
- `check_multiple_objects_for_match`: Calls a coordinate-and-distance check routine four times using pairs of global coordinate values at offsets 26198/26202, 26238/26242, 26278/26282, and 26318/26322, exiting early if any returns 1 in d7.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `check_coordinate_proximity_match`: Compares the low nibble of d2 against a global value plus 152 (both masked to clear the lower 4 bits), then checks whether d3 minus a global at offset 26186 equals 56; sets d7 to 1 on match or 0 otherwise.
- `check_adjacent_objects_and_update_counter`: Saves d0-d1, then performs three sequential object-list searches: first with d1 offset by -8 against a two-element identifier table, then with d1 offset by +8 against a ten-element table, then with d1 offset by -8 against a seven-element table.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `check_object_with_column_parity`: Saves d0-d1, loads two global coordinate values, adds 16 to the first and 8 to the second, then masks the first value with 15 and checks if bit 3 is clear (value less than 8).
- `check_object_opposite_column_parity`: Saves d0-d1, loads two global coordinate values, subtracts 16 from the first and adds 8 to the second, then masks the first value with 15 and checks if bit 3 is set (value 8 or greater).
- `frag_movem_clr_move_addi_bsr_rts_2`: Short code fragment that saves registers on the stack, then clears d7, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then adds 16 to d1, then copies 31212 to d5, then copies 3 to d6, then calls another routine, then restores saved registers from the stack, then returns.
- `check_object_below_current_position`: Saves d0-d1, then performs two sequential searches: first with the row coordinate offset by -9 against a three-element identifier table, and if that does not match, a second search at the unmodified coordinates against a two-element identifier table.
- `search_single_field_in_grid`: Computes a grid index from d0 and d1 using an 80-byte stride into a global table, reads the word at offset 162 of each entry, and loops over d6 candidate values from a pointer in d5 comparing them; sets d7 to 1 on match or jumps to another routine if no match is found.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `search_multiple_fields_in_grid`: Computes a grid index from d0 and d1 with an 80-byte stride, then compares each of d6 candidate values against four word fields at offsets 162, 82, 2, and optionally 242 within the entry; sets d7 to 1 on match or jumps to another routine if none match.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `search_field_with_alignment_check`: First checks that the low 2 bits of d1 are zero, then computes a grid index from d0 and d1 using an 80-byte stride into a global table and compares the word at offset 162 against d6 candidate values from a pointer in d5; sets d7 to 1 on match or branches away if no match.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_joystick_movement_and_2`: Clears a global flag, then performs three object-search checks at offsets around the current position; if any returns a collision it exits early.
- `initialize_display_and_load_resources`: Allocates three large memory blocks via exec.AllocMem (240 KB, 22 KB, and 80 KB) storing base pointers and sub-offsets into global variables.
- `shutdown_coppper_dma_and_free_memory`: Writes a COPPER jump address from a global into the COP1LCH register, clears COPJMP1, sets DMACON to 33760, then closes two libraries via CloseLibrary and frees three memory blocks of sizes an address, 22564, and 81920 bytes via FreeMem.
- `copy_grid_entries_inverted_planes_2`: Calls a copy subroutine four times in sequence, each time loading a different base table pointer from one of two globals, adding a distinct offset (322, 402, 424, or 350), advancing the source pointer by 2, setting a destination address to one of four code tables, and passing a count of 12, 8, 7, or 4 entries respectively.
- `copy_grid_entries_inverted_planes`: Loops d7+1 times, each iteration calling a routine that copies eight consecutive 16-bit words from a global table entry (indexed by doubling the word read from a0 and adding an offset of 47 or 48) into two output buffers pointed to by d5 and d5+640.
- `copy_grid_entries_with_sentinel_2`: Loops d7+1 times, reading a word from a0 for the first copy.
- `load_data_files_from_disk`: Opens and reads approximately 14 data files (including BLOCKS.D, COLORS.D, SCENERY.D, and sound files) into memory buffers via helper routines for open, read, and close; then copies a block of 2599 bytes from one buffer region to three other regions at offsets plus 7200, 9900, and 12600, followed by a nested delay loop.
- `load_scene_file_with_retry`: Attempts to open and read a file named SCENE000 into a global buffer; if the open fails it writes an incremented filename suffix (cycling through 001, 002, etc.) at offset 31090, clears a counter at offset 30910, and retries in a loop until the file opens successfully.
- `load_score_file_from_disk`: Opens and reads a file named SCORE into a buffer at global address 4526 with size 4526 bytes via helper routines; after closing the file it executes a nested delay loop of 65535 by 15 iterations before returning.
- `save_score_file_to_disk`: Locks a volume, uses dos.Info to check whether the disk is write-protected (comparing the protection byte at offset 8 of the info block against 82), and if writable opens a file named SCORE for writing then writes 192 bytes from global address 4526; finishes with a nested delay loop.
- `refresh_grid_tiles_types_e_and_10_to_12`: Scans a 75-by-40 grid of 16-bit entries indexed from a global table pointer, and for each cell whose value equals 14 it calls the tile-copy routine twice with indices 10 and 11 using computed source addresses offset by 640 bytes.
- `refresh_grid_tiles_types_10_to_12`: Performs three sequential nested loops over a 75-by-40 grid of 16-bit entries from a global table pointer.
- `validate_blitter_coordinates_and_fall`: Saves all data and address registers onto the stack, adds 24 to d7, then tests d6 and d7 for negative values or values exceeding 500.
- `pack_coordinates_into_blitter_registers`: Combines values from d6 and d7 through shifts, negation, addition of 24, and bitwise OR operations to produce a packed coordinate word, then merges bit 7 from the longword at the address in a3 before storing the result back through that pointer.
- `write_indexed_blitter_word_pairs`: Computes an offset by multiplying d0 by 4 and adding 288, then uses d0 scaled by 2 as a byte offset into the buffer pointed to by a0.
- `build_blitter_list`: Waits for bit 15 of VHPOSR, then builds a display list in copper memory at offset 112 of a global pointer table entry.
- `queue_blit_display_list`: Waits for bit 15 of the vertical blank register, then builds a display list in copper memory starting at offset 64 of a global pointer table.
- `clear_masks_and_copy_tile_block`: Fills two 4000-entry longword arrays with -1, then computes two offset globals (one set to 82, one to -80) and copies a 74-by-39 grid of 32-word tile blocks from a source table into four destination buffers spaced 48000 apart, using an index word read from the source to select each block.
- `call_open_5`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_close_5`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_read_5`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_read_6`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write_5`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `frag_movea_move_dbra_rts_4`: Short code fragment that copies 26138 to a0, then copies 1080 to d7, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then copies 8 to a fixed memory address (4 times in a row), then returns.

### Gold Hunter (1989)(O. Otterbach)(De).adf:4

- `load_help_text_and_wait_keypress`: Calls an initialization routine, reads 1005 bits from packed data into a buffer, stores the result, then loads two more data blocks.
- `handle_disk_change_via_sdr_poll`: Checks whether the CIAA disk serial data register equals 103 and a global counter at offset 652 is nonzero; if both conditions hold it decrements that counter and calls two subroutines, one of which refills a bit buffer and another that writes to a DOS file.
- `frag_cmpi_bne_2`: Short code fragment that compares a fixed memory address with 65, then branches if the last result was not zero.
- `frag_bsr_cmpi_bne_rts_2`: Short code fragment that calls another routine (2 times in a row), then compares a fixed memory address with 57, then branches if the last result was not zero, then calls another routine (2 times in a row), then compares a fixed memory address with 69, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_movea_move_clr_2`: Short code fragment that copies 800 to a0, then copies 736 to a1, then copies a0 to the memory at a1 (advancing a1), then clears d7, then clears d6.
- `split_text_buffer_into_line_pointers`: Reads bytes sequentially from a buffer in a0, counting newline characters; every time 22 newlines are counted it resets the counter, stores the current pointer into a table pointed to by a1, and increments a line counter in d6.
- `frag_clr_movea_move_addi_cmpi_bne_subi_2`: Short code fragment that clears d7, then copies 8992 to a0, then copies the memory at a0 (advancing a0) to d0, then adds 1 to d7, then compares d0 with 0, then branches if the last result was not zero, then subtracts 1 from d7, then copies d7 to a fixed memory address, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies 1005 to d2, then calls another routine, then copies 800 to d2, then calls another routine, then copies d0 to d6, then calls another routine, then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies 1005 to d2, then calls another routine, then copies 8992 to d2, then calls another routine, then copies d0 to d6, then calls another routine, then returns.
- `call_open_6`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_close_6`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_read_7`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `write_file_entry_to_disk`: Computes an offset by multiplying a global index by four, reads a start value and an end value from consecutive longwords in a table at that offset, subtracts to get the length, then calls dos.Write to write that many bytes from the table entry to a file described by a global file handle and buffer pointer.
- `call_write_6`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_write_7`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move_2`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address.
- `call_open_7`: Wrapper that calls the dos library function Open and returns its result to the caller.
- `call_close_7`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Gold Hunter (1989)(O. Otterbach)(De).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `load_bitmap_layout_entry_by_index`: Calls a helper that returns a value in d0; if nonzero, masks d0 to 8 bits, subtracts 1, multiplies by 6, indexes into a PC-relative table at offset 488 from a global base, copies three words from the selected entry into a global layout area starting at offset 798, then calls another routine before returning.
- `initialize_bitmap_layout_pointers`: Checks a flag word at a PC-relative address; if zero, sets it to 1, enables bit 1 of CIAA_PRA, then walks through a header table computing and storing eight pointer values into global variables.
- `update_audio_and_dma_parameters`: Updates a series of global variables or table entries with new audio register values and pointer-based offsets, while decrementing counters to trigger conditional updates to DMA or graphics-related pointers.
- `update_bitmapped_sprite_attributes`: Updates a pointer-based data structure or table, calculating new offsets and copying byte-sequences from a source buffer to a destination buffer.
- `parse_graphics_command_stream`: Parses a custom bytecode stream to update graphics or DMA-related parameters, such as pointer offsets, or setting bitmasks in a global variable.
- `configure_dma_and_interrupts`: Configures the DMA controller and interrupt enable or disable settings via the custom chip registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_audio_and_wait_fire_button`: Sets CIA port B to all outputs, writes 2 to CIAA PRA, calls several subroutines including audio channel reset and sprite table comparison, then busy-waits by polling bit 6 of CIAA PRA until the fire button is released.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `reset_audio_channels_hardware`: Calls three subroutines, then clears the length registers of all four Amiga audio channels (AUD0LEN through AUD3LEN) by writing zero to their addresses.
- `frag_movea_move_jsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to the memory at a0, then copies a fixed memory address to a1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then returns.
- `frag_movea_jsr_lea_move_addi_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then copies d0 to a6, then adds 50 to d0, then copies d0 to a fixed memory address, then returns.
- `setscreen`: Stores fixed low and high word values into three plane pointer variables and three alternate pointer variables, setting the starting screen buffer addresses.
- `frag_movea_move_rts_4`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to the memory at a0, then returns.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then copies an address to the memory at a0, then returns.
- `compare_and_copy_sprite_lookup_table`: Loops 199 times over an outer counter in d3.
- `copy_sprite_data_with_wrapping`: Computes a destination address from a base plus a global offset at address 5d44a, computes a source address from another base plus an offset at 5d472, then calls a copy routine.
- `frag_move_adda_dbra_rts`: Short code fragment that copies 14 to d6, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 38 to a1, then adds 38 to a0, then loops back while counting down d6, then returns.
- `scatter_words_into_stride_buffer`: Loops 174 times copying a word from a source pointer (global at address 5d47a) to a destination starting at address 5934e, advancing the destination by 8 bytes each iteration while the source advances by 2.
- `match_character_table_entries`: Loops 48 times comparing bytes from two tables pointed to by a0 and a1, copying matching longs from a second table at a2 into a global variable.
- `frag_movea_adda_move_dbra_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then adds a fixed memory address to a1, then copies 15 to d6, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 38 to a1, then adds 50 to a0, then loops back while counting down d6, then returns.
- `configure_blit_and_wait_for_completion`: Calls two helper routines, then sets BltCon0 to a fixed function value, clears BltCon1, sets BltAMod and BltDMod to 2, loads BltAPath and BltDPath from chip memory addresses, writes the blit size, and busy-waits by polling bit 6 of DMFCONR until the blit finishes.
- `blit_chunks_with_bitplane_masks`: Calls a setup routine, clears a global counter, configures BltCon0, BltCon1, BltAMod, BltBMod, BltDMod, and BltAFWM registers, then loops 19 times.
- `compute_blt_coordinates_set_size`: Advances two pointer registers by four bytes each, calls a subroutine to obtain a base address from the register in a5, then computes three long values by adding a global offset and dereferenced pointers from those two pointer registers.
- `frag_movea_cmpi_bne_rts`: Short code fragment that copies an address to a1, then copies an address to a3, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies an address to a1, then copies an address to a3, then returns.
- `frag_move_bra_6`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_rts_move`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was zero, then returns, then copies an address to a fixed memory address, then returns, then copies an address to a fixed memory address, then returns.
- `frag_bsr_move_btst_bne_rts`: Short code fragment that calls another routine, then copies 2544 to a fixed memory address, then copies 0 to a fixed memory address, then copies 1 to a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then copies 10260 to a fixed memory address, then tests bit 14 of a fixed memory address, then branches if the last result was not zero, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `cycle_display_page_pair_index`: Increments a global variable at address 69c86 and wraps it from 2 back to 0.
- `frag_movea_move_dbra_rts_5`: Short code fragment that copies an address to a0, then copies an address to a1, then copies 3200 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.

### Gold Hunter (1989)(O. Otterbach)(De).adf bytes 614400-619520 (code never loaded by a reference run)

- `start_audio_channel_zero_playback`: Disables DMA for channel 0 by writing 1 to DMACON, then sets AUD0LCH from a global variable, AUD0LEN to 5859, AUD0PER to 40, and AUD0VOL to 48.
- `start_audio_channels_zero_one_playback`: Disables DMA, sets AUD0LCH from a global variable, AUD0LEN to 10239, AUD0PER to 400, and AUD0VOL to 64, then re-enables DMA with bit 15 set.
- `frag_move_rts_11`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 9500 to a fixed memory address, then copies 375 to a fixed memory address, then copies 32 to a fixed memory address, then copies 32769 to a fixed memory address, then returns.
- `start_audio_channel_two_playback`: Checks a global flag; if it is not 1, disables DMA, sets AUD2LCH from a global variable, AUD2LEN and AUD2PER both to 800, AUD2VOL to 20, re-enables DMA with bit 15 set, and stores 1 into the flag.
- `check_map_entries_for_tile_values`: Adds 8 to d0, shifts d0 right by 3 and masks off bit 0, shifts d1 right by 3 and multiplies by 80, adds the two results together, then adds a global base pointer.
- `set_flag_and_compare_aligned_values`: Stores 1 into a global variable at offset 30948 and returns.
- `convert_number_to_three_digit_ascii_2`: Loads a 32-bit value from a global variable into d7, divides it by 100 (signed), extracts the quotient as the hundreds digit and the remainder.
- `count_and_compute_map_dimensions`: Loads a pointer from a global variable into a0, then loops 3080 times counting 16-bit words equal to 9 and stores the count in a global variable.

### Gold Hunter (1989)(O. Otterbach)(De).adf:intro#unpacked

- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns, then does the same 4 steps again.
- `load_bitmap_layout_entry_by_index_2`: Calls a helper that returns a value in d0; if nonzero, masks d0 to 8 bits, subtracts 1, multiplies by 6, indexes into a PC-relative table at offset 986 from a global base, copies three words from the selected entry into a global layout area starting at offset 798, then calls another routine before returning.
- `compute_bitmap_layout_pointers`: Checks a guard word at a PC-relative location; if zero, sets it to one, enables DMA via bit 1 of CIAA_PRA, then walks through a header structure computing seven pointer values by reading dimension words and multiplying them by stride constants (64, 64, row-count product, 12, 6, and 30), storing each result into successive global variables.
- `update_audio_and_dma_parameters_2`: Updates a series of global variables or table entries with new audio register values and pointer-based offsets, while decrementing counters to trigger conditional updates to DMA or graphics-related pointers.
- `update_bitmapped_sprite_attributes_2`: Updates a pointer-based data structure or table, calculating new offsets and copying byte-sequences from a source buffer to a destination buffer.
- `parse_graphics_command_stream_2`: Parses a custom bytecode stream to update graphics or DMA-related parameters, such as pointer offsets, or setting bitmasks in a global variable.
- `initialize_four_sprite_entries`: Disables DMA and sets interrupt enables, then loops four times initializing sprite descriptor structures of 74 bytes each: clears fields, reads two 16-bit values from a table to compute a sprite data pointer offset into chip memory, stores position counters at offsets 32 and 38, and copies three bytes from a secondary table entry into the descriptor.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `initialize_audio_channels_and_dma`: Calls three subroutines in sequence then returns.
- `frag_movea_move_jsr_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to the memory at a0, then copies a fixed memory address to a1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then returns.
- `frag_movea_jsr_lea_move_addi_rts_2`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then copies d0 to a6, then adds 50 to d0, then copies d0 to a fixed memory address, then returns.
- `setscreen_2`: Stores fixed low and high word values into three plane pointer variables and three alternate pointer variables, setting the starting screen buffer addresses.
- `frag_movea_move_rts_5`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to the memory at a0, then returns.
- `copy_sprite_data_with_wrapping_2`: Begins with a short pointer-swap sequence that stores a dereferenced global into another global then overwrites the first with a fixed address.
- `compare_and_copy_block_data`: Loops 199 times.
- `copy_block_and_wrap_offset`: Computes a source address from a base plus an offset in one global variable and a destination address from another base plus an offset in a second global variable, then calls a copy routine to transfer data between them.
- `frag_move_adda_dbra_rts_2`: Short code fragment that copies 14 to d6, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 38 to a1, then adds 38 to a0, then loops back while counting down d6, then returns.
- `scatter_words_into_stride_buffer_2`: Loops 174 times copying a word from a source pointer (global at address 5d47a) to a destination starting at address 5934e, advancing the destination by 8 bytes each iteration while the source advances by 2.
- `advance_intro_frame_pointer`: Loads a frame pointer from a global variable and compares its first byte against a source table at a fixed address; if they match, it copies 48 longs from a second table into a destination global.
- `frag_movea_adda_move_dbra_rts_2`: Short code fragment that copies an address to a0, then copies an address to a1, then adds a fixed memory address to a1, then copies 15 to d6, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then adds 38 to a1, then adds 50 to a0, then loops back while counting down d6, then returns.
- `blit_intro_screen_frame`: Saves all registers, calls three subroutines (a raster wait, a scatter-copy of words into a buffer, and a frame counter increment), then configures the blitter with BltCon0 set to 3580 for a word-mask fill pattern, source A path at chip address corresponding to 6bbd0, destination D at 6bbce, and size 459.
- `blit_screen_with_word_masks`: Configures the blitter registers for a custom fill pattern (BltCon0 set to 3580, BltAFWM to 65535, BltAMod to 50, BltBMod and BltDMod to 38), then loops 19 times writing eight successive word masks into BltALWM (from 49152 down to 3) and calling a blit-wait helper each time.
- `set_blt_pointers_and_wait_for_completion`: Advances pointer tables in a2 and a4 by 4, saves a5 to a0, calls a helper, then computes BltAPath and BltDPath by adding offsets from the global at address 5d452 and two indexed tables; writes these plus BltBPath to BLTAPTH, BLTBPTH, BLTDPTH, sets BltSize to 1089, and polls bit 6 of DMFCONR until the blit completes.
- `select_data_pointers_by_flag`: Loads address 6817e into a1 and a3, then tests a global variable at address 69c86.
- `set_blitter_destination_pointer`: Tests a global variable at address 69c86; if zero it writes address 68106 to the BltDpth hardware register, and if one it writes 60906 instead.
- `blit_screen_region_and_wait`: Calls a subroutine to set the blitter destination pointer based on a global flag, then configures BltCon0 to 9f0, clears BltCon1, sets BltAMod and BltDMod to 1, writes a source address to BltAPth, sets BltSize to 2814 (hex) for a large block copy, then polls bit 6 of DMaconR in a loop until the blitter finishes.
- `advance_intro_frame_counter`: Increments a global frame counter by one and wraps it back to zero when it reaches two.
- `frag_movea_move_dbra_rts_6`: Short code fragment that copies an address to a0, then copies an address to a1, then copies 3200 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
