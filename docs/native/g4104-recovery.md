# Game 4104 (jump machine (1987)(kingsoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04104). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902816 top-level bytes in 81 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 336 of 336 named (0 author symbols), 336 of 336 described (74 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 336 of 336 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 15322 bytes, 79 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7831 of 7886 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 533844 |
| code | 29518 |
| data | 170243 |
| padding | 23803 |
| unused | 145408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Jump Machine (1987)(Kingsoft).adf:lader | 2 | 21 | 1 |
| ren | 2 | 117 | 2 |
| dir | 2 | 413 | 24 |
| seka | 3 | 417 | 9 |
| del | 2 | 413 | 24 |
| copy | 2 | 622 | 35 |
| list | 2 | 337 | 24 |
| wait | 2 | 117 | 2 |
| Port-Handler | 1 | 308 | 1 |
| Disk-Validator | 1 | 332 | 1 |
| Ram-Handler | 1 | 1020 | 55 |
| Jump Machine (1987)(Kingsoft).adf:intro | 2 | 89 | 4 |
| diskfont.library | 13 | 830 | 67 |
| Jump Machine (1987)(Kingsoft).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 255 | 7 |
| Jump Machine (1987)(Kingsoft).adf:spiel (raw code file, load address unknown) | 1 | 2585 | 79 |

## Cases handled

- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: file level/lv012.iff (header 16324 bytes, blocks hold 13664): its blocks are judged as raw blocks outside the filesystem
- runtime segment an address: 252 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf:c/seka: HQC Cruncher 2.0 (xfd) stream found by ancient scan (20692 -> 24028 bytes) but only 0 of 12 sampled windows are in reference RAM: not used
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf:spiel: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: blocks 22-32 (bytes 11264-16896) outside the filesystem hold data, not code (opcode density 0.041, entropy 5.87)
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: blocks 44-54 (bytes 22528-28160) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.64)
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: blocks 66-76 (bytes 33792-39424) hold ASCII text
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: blocks 1085-1085 (bytes 555520-556032) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.96)
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: blocks 1298-1303 (bytes 664576-667648) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.35)
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: blocks 1309-1330 (bytes 670208-681472) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.65)
- jump machine (1987)(kingsoft)/Jump Machine (1987)(Kingsoft).adf: blocks 1337-1341 (bytes 684544-687104) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.50)

## Cracktros (kept, not protection)

- Jump Machine (1987)(Kingsoft).adf:intro

## Copy protection found

- `configure_audio_sample_channel` (spiel (raw code file, load address unknown)): Loads sample and channel fields through a0, a3, a5 and a6, configures DMA and audio parameters, applies effect modes, and returns updated d0 and d1 state. Kind: disk hardware check. Pass path: The routine configures audio sample channels using ADKCON register settings. When the check passes (i.e., the disk is valid), it sets up proper DMA and audio channel configuration, with the final branch being taken when bVar8 != 0xe and the.

## Functions


### Jump Machine (1987)(Kingsoft).adf:lader

- `load_spiel_and_jump_to_image`: Opens dos.library, opens the file named spiel in mode 1005, reads up to 65535 bytes into the destination, closes the file, clears d0 and jumps there.

### ren

- `build_runtime_frame_for_ren`: The c/ren entry allocates and initializes a runtime frame, copies sixteen longwords of state when available, installs a callback and returns zero or minus one.
- `ren_forward_d1_as_result`: The c/ren callback copies longword d1 into d0, then branches into its parent entry's shared successful return path.

### dir

- `build_runtime_frame_for_dir`: The c/dir entry allocates and fills a runtime frame, preserves sixteen longwords of state, installs its callback and returns zero or minus one.
- `dir_forward_d1_as_result`: The c/dir callback moves longword d1 into d0 and branches to the shared success return inside its containing entry.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_dir_search_record`: The c/dir entry writes one at offset four of a1, copies the longword from forty bytes before a4 to offset eight, then branches onward.
- `compare_dir_table_candidate`: Combines the counter at a1 offset four with the base before a4, scales by four, compares the selected table longword with a1's first longword and jumps through a6 on equality.
- `advance_dir_table_or_append`: Increments the a1 counter, retries while within its limit, otherwise increments the count before a4, stores a1's first longword in the scaled table slot and jumps through a6.
- `set_dir_scan_failure_marker`: Toggles an indexed byte, pops a longword through a0, compares two counters before a4, and writes 255 to the result field when the first is not greater.
- `read_next_dir_indexed_byte`: Increments the cursor before a4, combines it with four times a base index, zero-extends the selected byte into d2, stores d2 in the result field and jumps through a6.
- `dispatch_dir_token_calls`: Toggles a bit at displacement 25976 from a6, compares a field with decimal 39, conditionally calls through a5, calls again unconditionally and jumps through a6.
- `prepare_dir_pair_and_call`: Toggles an indexed byte, copies two longwords before a4 into a1 fields, sets d0 to twenty, calls through a5 and branches to token dispatch.
- `mark_dir_value_missing`: Writes minus one to the field two hundred bytes before a4, loads d1 from a1 and branches to the shared c/dir dispatch path.
- `fetch_dir_hash_operands`: Calls through a5 with d0 equal to thirty-two, loads d2 from a1, calls again with d0 equal to twenty, loads d1 and branches onward.
- `parse_dir_parenthesized_value`: Calls through a5 with d0 twenty, stores returned d1 through a1, checks token forty-one, optionally writes minus one, calls again and branches with refreshed d1.
- `route_dir_token_type`: Reads the token at a1 offset four and branches according to values minus one, thirty-five, forty, forty-one or 124, using d2 through d6 for comparisons.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `parse_dir_chained_expression`: Clears a1 offset four, calls through a5 to obtain values, tests tokens 124, forty-one and minus one, optionally calls again, then branches to assignment or continuation paths.
- `store_dir_indexed_byte`: Builds an index from a1 and a value before a4, stores the low byte of another field through a0, updates a1, calls through a5 and branches onward.
- `call_dir_binary_operation`: Loads d2 from a field before a4 and d1 from a1 offset eight, sets d0 to twenty-four, calls through a5 and branches back into expression parsing.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `follow_dir_byte_chain`: Repeatedly reads an indexed byte through a0, stores it at a1 offset eight, writes a1 byte seven back to that slot, replaces a1's index, and jumps through a6 when zero.
- `choose_dir_chain_operand`: Toggles an indexed byte, pops a longword from a0, stores d1 at a1 offset eight, tests d1, and substitutes d2 before branching when d1 is zero.
- `branch_to_dir_chain_step`: Performs one unconditional branch into the middle of the c/dir byte-chain path and executes no register or memory operation itself.
- `walk_dir_chain_to_zero`: Repeatedly follows indexed bytes through a0 using a base before a4 until the next is zero, writes byte seven from a1 to the terminal slot, loads d1 and jumps through a6.

### seka

- `load_and_relocate_hunk_image`: Forbids task switching, opens dos.library, allocates hunk tables and segments, parses supported hunk records, applies relocations, records errors and transfers control after loading.
- `read_next_hunk_longword`: Loads the current hunk stream pointer, copies its longword into the current-value field, advances the pointer by four, stores it back and returns.
- `allocate_hunk_segment_or_cleanup`: Computes a segment size and memory requirements, allocates memory or records error three, stores successful segment pointers, and later permits tasks after freeing allocations and closing the library.
- `close_loader_library_and_permit`: Closes the saved library when nonzero, calls the loader cleanup target, invokes Permit through exec, clears d0 and returns.
- `free_hunk_table_allocations`: Tests each of two saved allocation pointers and frees each nonzero block using four times the hunk count plus four, then returns.
- `measure_string_and_library_call`: Saves a0, calls the library vector at minus sixty, restores the string pointer, counts bytes through its zero terminator in d3, calls the minus forty-eight vector and returns.
- `decompress_backward_bitstream`: Decodes a backward bitstream from a0 into bytes ending at a1, using literal and copy runs; on checksum failure it flashes COLOR00 and reaches the terminal instruction.
- `refill_backward_bit_buffer`: Predecrements a0 to load d0, exclusive-ors that longword into d5, sets extend, rotates d0 right through extend once and returns.
- `extract_bits_with_color_trace`: Clears d2, writes d0 to COLOR00 for each requested bit, shifts or refills d0 from predecremented a0, rotates bits into d2 and returns.

### del

- `build_runtime_frame_for_del`: The c/del entry allocates and initializes its runtime frame, saves sixteen longwords of state, installs a callback and returns zero or minus one.
- `del_forward_d1_as_result`: The c/del callback copies longword d1 into d0, then branches to the shared successful return path in its parent entry.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_del_search_record`: The c/del entry stores one at a1 offset four, copies the field forty bytes before a4 to offset eight, then branches onward.
- `compare_del_table_candidate`: Forms a scaled c/del table index from a counter and base, compares the selected longword with a1's first value, and jumps through a6 when equal.
- `advance_del_table_or_append`: Advances the c/del counter and retries within its limit; otherwise increments the table count, appends a1's value at the scaled slot and jumps through a6.
- `set_del_scan_failure_marker`: Toggles an indexed byte, pops through a0, compares two c/del counters and stores 255 in the result field when the first counter is not greater.
- `read_next_del_indexed_byte`: Advances the c/del cursor, adds it to four times the base index, zero-extends the selected byte into d2, stores the result and jumps through a6.
- `dispatch_del_token_calls`: Toggles a bit at displacement 25976 from a6, compares a c/del field with 39, conditionally calls through a5, calls again unconditionally and jumps through a6.
- `prepare_del_pair_and_call`: Toggles an indexed byte, copies two c/del fields into a1, sets d0 to twenty, calls through a5 and branches to the token router.
- `mark_del_value_missing`: Stores minus one two hundred bytes before a4, loads d1 from the first longword at a1 and branches to c/del's shared dispatch path.
- `fetch_del_hash_operands`: Calls through a5 with d0 thirty-two, loads d2 through a1, calls again with d0 twenty, loads d1 and branches to shared c/del dispatch.
- `parse_del_parenthesized_value`: Calls through a5 with d0 twenty, stores d1 through a1, checks token forty-one, optionally stores minus one, calls again and branches with the new d1.
- `route_del_token_type`: Loads a1 offset four and dispatches c/del tokens by comparing against minus one, thirty-five, forty, forty-one and 124 using d2 through d6.
- `indirect_jump_stub_3`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `parse_del_chained_expression`: Clears a1 offset four, obtains values through a5, checks c/del tokens 124, forty-one and minus one, optionally performs another call, then branches to assignment or continuation.
- `store_del_indexed_byte`: Computes a c/del index from a1 and a field before a4, stores another field's low byte through a0, updates a1, calls through a5 and branches onward.
- `call_del_binary_operation`: Loads a c/del operand into d2 and a1 offset eight into d1, sets d0 to twenty-four, calls through a5 and branches back to expression parsing.
- `indirect_jump_stub_4`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `follow_del_byte_chain`: Follows indexed c/del bytes through a0, saves each at a1 offset eight, writes a1 byte seven to the slot, replaces the current index and jumps through a6 after zero.
- `choose_del_chain_operand`: Toggles an indexed byte, pops a longword through a0, stores d1 at a1 offset eight, tests it and substitutes d2 before branching when zero.
- `branch_to_del_chain_step`: Executes only an unconditional branch into the middle of the c/del chain operation, without directly changing any register or memory value.
- `walk_del_chain_to_zero`: Follows c/del indexed bytes using a base field until the next byte is zero, writes a1 byte seven at the terminal slot, loads d1 and jumps through a6.

### copy

- `build_runtime_frame_for_copy`: The c/copy entry allocates and fills a runtime frame, preserves sixteen longwords of state, installs its callback and reports success as zero or failure as minus one.
- `copy_forward_d1_as_result`: The c/copy callback moves longword d1 into d0 and branches to the common successful return path of its containing entry.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `search_copy_table_for_value`: Copies the c/copy table limit into a1, scans entries from index one for a1's first longword, and branches to append when the counter exceeds the limit.
- `append_copy_table_value`: Increments the c/copy count before a4, combines it with the base, scales by four, stores a1's first longword in that table slot and jumps through a6.
- `set_copy_scan_failure_marker`: Toggles an indexed byte, pops a longword through a0, compares c/copy counters and writes 255 to the result field when the first is not greater, then branches onward.
- `advance_copy_index_read_byte`: Increments the long index at a4 offset minus 108, reads one unsigned byte through a0 using a scaled base, stores it at minus 112, then jumps through a6.
- `conditional_double_dispatch_copy`: Toggles a d3 selected bit at a6 offset 25976, compares 39 with a4 offset minus 168, calls through a5 once or twice with d0 set to 12, then jumps through a6.
- `copy_pair_then_dispatch_20`: Conditionally branches after toggling an indexed byte, copies two longs from a4 offsets minus 200 and minus 204 into a1, calls through a5 with d0 equal to 20, then branches onward.
- `mark_copy_state_minus_one`: Sets d1 to minus one, stores it at a4 offset minus 192, reloads d1 from a1, and jumps through a6.
- `dispatch_32_then_20_loads`: Calls through a5 with d0 equal to 32, loads d2 from a1, calls again with d0 equal to 20 after advancing a4 by 276, loads d1, then jumps through a6.
- `preserve_value_test_41_copy`: Loads d1 from a1, calls through a5 with d0 equal to 20, restores d1 to a1, conditionally writes minus one at a4 offset minus 192, calls again, and jumps through a6.
- `select_copy_action_by_tag`: Reads the long at a1 offset 4 and branches according to values minus one, 35, 40, 41, or 124, using d2 through d6 for the comparisons.
- `parse_copy_entry_by_marker`: Clears a1 offset 4, calls through a5 to obtain values, tests markers 124, 41, and minus one at a4 offset minus 344, optionally performs a second call, then transfers control.
- `store_indexed_copy_byte`: Scales the long at a4 offset minus 348, adds the a1 index, writes the low byte from a4 offset minus 340 through a0, updates a1, calls through a5 with d0 equal to 24, then branches.
- `dispatch_saved_copy_values`: Loads d2 from a4 offset minus 340 and d1 from a1 offset 8, calls through a5 with d0 equal to 24 after advancing a4 by 136, then branches backward.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `follow_copy_byte_chain`: Repeatedly reads an unsigned byte through a0 using a scaled value from a4 offset minus 484 and the current a1 index, replaces that byte from a1 offset 7, and follows the saved byte until zero.
- `copy_bytes_between_grid_regions`: Reads two byte values from the table at a0 indexed by d1 and d2 (each shifted left by 2), stores them into offsets 8, 12, and 16 of the structure in a1.
- `frag_move_add_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `copy_and_transform_grid_cells`: Copies a byte from the table at a0 indexed by d2 to the position indexed by d1 (both shifted left by 2).
- `indirect_jump_stub_8`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `allocate_memory_and_check_result`: Calls through a5 with function code 16 using the base at offset 116 of a2, storing the result into offset 4 of a1.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.
- `store_value_and_check_occupancy`: Calls through a5 with function code 20 using the base at offset 236 of a2, then stores the returned long into the table at a0 at the position indexed by offset 4 of a1 (shifted left by 2).
- `allocate_grid_region_pointers`: Allocates three grid regions by calling through a5 with function codes 24, 28, and 32, storing the resulting pointers at offsets 12, 16, and 20 of the structure in a1.
- `free_grid_regions_compute_flags`: Frees up to four grid regions by calling through a5 with function code 72, passing pointers from offsets 8 and 4 of the structure in a1 along with computed sizes derived from global values at offsets 624 and 244 of a2.
- `free_grid_regions_and_compute_flags_3`: Frees up to six grid regions by calling through a5 with function code 72 for nonzero pointers at offsets 8, 16, 20, 24, 28 and 44 of the structure in a1, then computes a combined flag from the values at offsets 28 and 32 of the structure and stores the result at offset 56.
- `free_grid_regions_and_compute_flags_2`: Frees up to six grid regions by calling through a5 with function code 72 for nonzero pointers at offsets 8, 16, 20, 24, 28 and 44 of the structure in a1, then computes a combined flag value from the results stored at offsets 28 and 36 of that structure.
- `frag_moveq_movea_jsr_tst_beq_move_bra`: Short code fragment that loads 1 into d1, then loads 72 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was zero, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `allocate_grid_region_and_set_error`: Calls through a5 with function code 72 to allocate a grid region using the pointer at offset 52 of the structure in a1, saving the result at offset 28; if the result is not positive, sets offset 48 to -1 and calls again with argument 0 to allocate another region stored at offset 36, then branches out.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `free_grid_regions_and_compute_flags`: Frees up to six grid regions by calling through a5 with function code 72 for nonzero pointers at offsets 8, 16, 20, 24, 28 and 44 of the structure in a1, using base addresses from offsets 244, 248, 252 and 256 of a2.
- `frag_lea_move_lsr_moveq_movea_jsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies d1 to d2, then copies the memory at an offset from a1 to d1, then loads 72 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `validate_and_allocate_grid_region`: Checks that offset 32 of a1 is nonzero; if so, calls through a5 with function code 72 using the base at offset 292 of a2.

### list

- `initialize_list_runtime`: Calls several services through a5, sizes and initializes a longword workspace, copies sixteen longs when available, installs an entry address, and returns zero on success or minus one on failure.
- `return_d1_via_list_exit`: Copies d1 into d0 and branches to the shared list exit path.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_list_match_state`: Stores one at a1 offset 4, copies the long from a4 offset minus 40 into a1 offset 8, then branches to the list comparison path.
- `compare_list_slot_value`: Adds the list position at a1 offset 4 to the base at a4 offset minus 44, scales it by four, compares the indexed a0 long with a1, and either branches or jumps through a6.
- `advance_list_slot_or_store`: Increments a1 offset 4, repeats comparison while it remains within a1 offset 8, otherwise increments a4 offset minus 40 and stores the a1 long into the scaled a0 slot before jumping through a6.
- `reject_list_index_over_limit`: Toggles an indexed byte, consumes a long through predecremented a0, compares a4 offsets minus 112 and minus 116, and writes minus one at minus 120 when the limit is not exceeded.
- `advance_list_index_read_byte`: Increments the long at a4 offset minus 116, combines it with four times the base at minus 128, reads an unsigned byte through a0, stores it at minus 120, then jumps through a6.
- `conditional_double_dispatch_list`: Toggles a d3 selected bit at a6 offset 25976, compares 39 with a4 offset minus 176, calls through a5 once or twice with d0 set to 12, then jumps through a6.
- `copy_list_pair_then_dispatch`: Conditionally branches after toggling an indexed byte, copies longs from a4 offsets minus 208 and minus 212 into a1, calls through a5 with d0 equal to 20, then branches onward.
- `mark_list_state_minus_one`: Sets d1 to minus one, stores it at a4 offset minus 200, reloads d1 from a1, and branches to the shared list continuation.
- `dispatch_list_32_then_20`: Calls through a5 with d0 equal to 32, loads d2 from a1, calls again with d0 equal to 20 after advancing a4 by 288, loads d1, then branches onward.
- `preserve_list_value_test_41`: Loads d1 from a1, calls through a5 with d0 equal to 20, writes d1 back, conditionally stores minus one at a4 offset minus 200, calls again, and branches to the shared continuation.
- `select_list_action_by_tag`: Reads the long at a1 offset 4 and branches according to values minus one, 35, 40, 41, or 124, using separate data registers for each comparison.
- `indirect_jump_stub_5`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `parse_list_entry_by_marker`: Clears a1 offset 4, calls through a5 to obtain values, tests markers 124, 41, and minus one at a4 offset minus 360, optionally performs another call, then branches to a selected continuation.
- `store_indexed_list_byte`: Scales the long at a4 offset minus 364, adds the a1 index, writes the low byte from a4 offset minus 356 through a0, updates a1, calls through a5 with d0 equal to 24, then branches.
- `dispatch_saved_list_values`: Loads d2 from a4 offset minus 356 and d1 from a1 offset 8, calls through a5 with d0 equal to 24 after advancing a4 by 140, then branches backward.
- `indirect_jump_stub_6`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `follow_list_byte_chain`: Repeatedly reads an unsigned byte through a0 using four times the value at a4 offset minus 504 plus the current a1 index, replaces it from a1 offset 7, and follows saved bytes until zero.
- `select_nonzero_list_value`: After a bit toggle and conditional branch, consumes a long from a0, stores d1 at a1 offset 8, and uses d1 when nonzero or copies d2 into d1 before branching.
- `branch_to_list_value_test`: Branches directly to the later list value test without changing registers or memory.
- `scan_list_chain_to_zero`: Follows bytes through a0 using four times the value at a4 offset minus 560 and the current a1 index until a zero byte is found, then writes a1 offset 7 there and loads d1 from offset 8.

### wait

- `initialize_wait_runtime`: Calls services through a5, allocates and initializes a longword workspace, optionally copies sixteen longs, installs the wait entry address, and returns zero on success or minus one on failure.
- `return_d1_via_wait_exit`: Copies d1 into d0 and branches to the shared wait exit path.

### Port-Handler

- `run_port_handler_dispatch`: Initializes a port handler workspace, clears indexed tables, invokes services through a5, dispatches packet types from memory, and updates handler state before transferring control through indirect paths.

### Disk-Validator

- `validate_disk_structures`: Initializes validator fields and tables, repeatedly calls services through a5, scans indexed disk metadata, compares returned values, and updates validation counters and storage entries.

### Ram-Handler

- `run_ram_handler_packets`: Initializes RAM handler tables and identifiers, receives packet values through service calls, dispatches numerous packet types, updates indexed state, and repeatedly returns to the packet loop.
- `release_ram_handler_resources`: Uses the index at a2 offset 604 to load d1 through a0, calls through a5 with d0 equal to 12 and a4 advanced by 28, then calls again using a2 offset 8 before jumping through a6.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `load_shift_store`: Loads a value from a memory location pointed to by a1, shifts it left by two bits, uses the result as an offset to read from another memory location, and stores the read value at offset 4 of the structure pointed to by a1.
- `initialize_and_process`: Loads data from memory, performs shift operations, calls routines to process the data, and updates a value in the structure pointed to by a1.
- `validate_and_update`: Calculates a memory address using shift operations, loads a value from that location, compares it with a constant, and updates a field in the structure at a1 based on the comparison result.
- `initialize_structure`: Copies a value from memory at an offset from a0 to a register, then stores that value at an offset from a1.
- `copy_and_process`: Copies data from memory at an offset from a1 to a register, shifts the value left by two bits, then copies data from a table indexed by that shifted value to another location.
- `frag_move_lsl_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a1 to d2, then copies an indexed entry from a0 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `update_structure_fields`: Processes multiple memory locations using shift operations and table lookups to update fields in a structure.
- `frag_move_cmp_bne_lsl_bra`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_lsl_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to d2, then copies the memory at an offset from a1 to d1, then loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_nop_tst_bne_move_moveq_bra`: Short code fragment that pauses for one no-operation step, then tests d2, then branches if the last result was not zero, then copies 232 to the memory at an offset from a2, then loads 0 into d1, then jumps to another point in the code.
- `copy_and_update`: Copies data between memory locations using calculated addresses based on values from a1, performs shift operations to determine source and destination offsets, updates specific memory locations with calculated values, and then loops back to continue processing.
- `copy_and_loop`: Copies data between memory locations using calculated addresses, increments a counter, and continues looping until the counter reaches a specified limit.
- `copy_and_update_memory`: Calculates memory addresses using shift operations and adds values, then copies data between memory locations.
- `initialize_and_process_2`: Initializes a counter with the value 20, adjusts stack pointer by adding a constant, calls another routine through a function pointer, stores a value from a register into memory at offset 8 of a structure, calculates an address using arithmetic operations, stores that calculated address at offset 20 of the same structure, and branches based on the value in the register.
- `load_and_process`: Loads values from specific offsets in a structure, performs calculations to determine an address, calls another routine with those parameters, then updates fields in the structure based on the result.
- `frag_move_moveq_lea_jsr_tst_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `validate_and_continue`: Loads values from a structure, calls another routine with calculated parameters, and continues execution based on whether the result is zero or non-zero.
- `frag_moveq_movea_jsr_move_tst_bne_bra`: Short code fragment that loads 24 into d1, then loads 68 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies 221 to the memory at an offset from a2, then loads 0 into d1, then jumps to another point in the code.
- `process_and_store`: Calculates memory addresses using shift operations, loads data from those locations, performs function calls to process values, and stores results back into the structure at a1.
- `update_and_compare`: Reads byte values from memory locations, performs arithmetic operations to calculate addresses, and writes bytes to memory.
- `process_and_branch`: Processes data through multiple steps including shift operations and function calls, then updates structure fields based on test conditions.
- `frag_move_moveq_lea_jsr_tst_bne_bra_2`: Short code fragment that copies the memory at an offset from a1 to d2, then copies the memory at a1 to d1, then loads 28 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then jumps to another point in the code.
- `indirect_jump_stub_7`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `conditional_update`: Performs a series of conditional tests on memory values and updates structure fields accordingly.
- `frag_move_moveq_bra`: Short code fragment that copies 212 to d1, then copies d1 to the memory at an offset from a2, then loads 0 into d1, then jumps to another point in the code.
- `frag_moveq_add_move_lsl_bra`: Short code fragment that loads 3 into d1, then adds the memory at a1 to d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to the memory at an offset from a2, then jumps to another point in the code.
- `calculate_and_compare`: Loads a byte value from memory, adds it to a constant, uses the result as a value for another operation, loads a value from memory at an offset, performs a shift operation on that value, and calls a routine through a function pointer with calculated parameters.
- `update_and_compare_2`: Copies a value from one memory location to another, calculates an address using shift operations, loads data from that address, compares it with zero, and updates a field in the structure based on the comparison.
- `validate_and_set_flag`: Reads byte values from memory, performs bitwise operations, and compares the results with constants.
- `frag_moveq_move_bra`: Short code fragment that loads 1 into d1, then copies d1 to the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_and_compare`: Processes byte values through shift operations and function calls, then performs multiple comparisons against constants.
- `frag_addq_move_cmp_bge_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 255 into d1, then jumps to the address in a6.
- `setup_and_branch`: Calls a routine with calculated parameters, stores the result in a structure, calculates another address using shift operations, stores that value in the structure, and continues execution based on whether the result is zero.
- `update_and_test_loop`: Updates memory locations with calculated values from shift operations and function calls.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_move_moveq_lea_jsr_tst_bne_bra_3`: Short code fragment that copies d3 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `update_memory_structure`: Processes multiple memory locations using shift operations and stores values at calculated offsets.
- `frag_tst_bne_move_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then copies the memory at an offset from a2 to d1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_pointer_chain_in_table`: Loops by reading a long from the table at a0 indexed by the value at offset 4 of the structure in a1 (shifted left by 2), storing it back, and repeating while the new value differs from the original key at offset 0.
- `frag_move_lsl_jmp_2`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to the address in a6.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_chain_and_validate_links`: Loops by reading a long from the table at a0 indexed by the value at offset 8 of a1 (shifted left by 2), storing it back, and repeating while the new value's field at offset 4 differs from the original key at offset 0.
- `frag_moveq_movea_jsr_move_tst_bne_bra_2`: Short code fragment that loads 6 into d1, then loads 24 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `allocate_three_resources_via_system`: Calls through a5 with function code 60 using the base at offset 56 of a2, stores the result into offset 48 of a1.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_add_lsr_bra`: Short code fragment that copies 600 to d1, then adds a2 to d1, then shifts d1 right by 2, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_chain_and_copy_entry`: Loops by reading a long from the table at a0 indexed by the value at offset 4 of a1 (shifted left by 2), storing it back, and repeating while the new value is nonzero and differs from the original key at offset 0.
- `copy_table_entry_by_index`: Reads the long at offset 0 of a1 as an index, shifts it left by 2, reads the long at offset 4 of a1 as a second index shifted left by 2, then copies the long from the first indexed position in the table at a0 to the second indexed position.
- `frag_nop_clr_move_bra`: Short code fragment that pauses for one no-operation step, then clears the memory at an offset from a1, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_and_increment`: Copies data between memory locations using calculated addresses, then increments a counter and compares it with a limit to control execution flow.

### Jump Machine (1987)(Kingsoft).adf:intro

- `copy_unpack_and_launch_intro`: Copies 3360 bytes from the embedded source to the destination, calls the unpacker, executes the copied code, clears d0, and returns.
- `decompress_intro_backward`: Decodes control bits and copy lengths from data before a0, writes literal or referenced bytes backward through a2 until reaching a1, and flashes COLOR00 if the final check fails.
- `refill_intro_bit_buffer`: Loads a long by predecrementing a0, exclusive ors it into d5, sets the extend flag, rotates d0 right through extend once, and returns.
- `extract_intro_bit_field`: Decrements d1, clears d2, shifts bits from d0 into d2, refilling d0 from predecremented a0 and updating d5 when empty, then returns after the counted iterations.

### diskfont.library

- `enter_diskfont_library`: Branches directly to the diskfont library entry implementation without modifying registers or memory first.
- `create_diskfont_library_base`: Saves a0 and a2, requests 56 bytes through the library vector at minus 84, stores the original a0 at offset 34 when successful, calls the vector at minus 396, and returns one.
- `open_diskfont_dependencies`: Saves the executive and library bases, opens dos.library and graphics.library through the vector at minus 552, initializes a three-link structure at library offset 42, returns the library base, or follows failure cleanup.
- `close_diskfont_and_free_base`: Closes the saved dependency through the vector at minus 414, computes the complete library allocation from words at offsets 16 and 18, frees it through the vector at minus 210, clears d0, and branches to exit.
- `expunge_unused_diskfonts`: Walks the library font list, removes entries whose use count is not positive, unloads each segment through the DOS vector at minus 156, unlinks a valid secondary node, decrements offset 40, and continues.
- `expunge_diskfont_library`: When open counts at offsets 38 and 40 permit, closes both saved libraries, calculates and frees the complete library allocation, unlinks the base, restores the saved segment value into d0, and returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `open_diskfont_library`: Clears bit seven at library offset 14, increments the word open count at offset 38, copies a6 into d0, and returns.
- `close_diskfont_library`: Decrements the word at library offset 38, and when it reaches zero with bit seven set at offset 14, jumps through the library vector at minus 18.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `begin_collect_diskfont_entries`: Creates a 272 byte stack frame, saves d2 through d7 and a2 through a5, prepares output bounds, optionally reads the graphics font list, counts the first name string, and branches into entry construction.
- `reserve_memory_for_font_name`: Converts d4 to an unsigned length, subtracts it from the output pointer at frame offset minus 4, subtracts that length plus 10 from d2, loads the name pointer from a0 offset 10, clears d3, and branches.
- `copy_font_name_and_record`: Copies d4 bytes from a1 into the buffer at frame offset minus 4 plus d3, then writes a ten byte type-one record from a0, increments the record count, advances a2, follows the next node, and branches.
- `scan_fonts_directory_entries`: If bit one of d1 is set, allocates 260 bytes, locks FONTS, examines directory entries, filters names and file types through several calls, and begins copying candidate names into the output buffer.
- `reserve_space_for_disk_font`: Subtracts d4 from the output pointer and d2, and when space remains points a1 at a3 offset 8, clears d3, and branches to copying a disk font name.
- `copy_disk_font_name_header`: Copies d4 bytes from a1 into the output buffer, calls a read function with d6 and a four byte header buffer, verifies a four byte result and the 3840 marker, clears d3, then branches.
- `append_disk_font_records`: Reads 260 byte records through a helper, and when each full record fits, writes a type-two ten byte descriptor using frame fields, increments the count and destination, repeats by the stored record count, closes d6, then branches.
- `cleanup_font_scan_resources`: Calls three cleanup functions using the saved handle, d5, and a3 with size 260, then returns the negated d2 when d2 is negative or zero otherwise through the shared exit.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `begin_score_font_candidate`: Saves d2 through d6, loads two arguments, returns the alternate path when the word at candidate offset 256 is zero, otherwise starts d5 at 32767 and adjusts it from the size difference.
- `score_font_style_mismatches`: Subtracts 256 times d2 from d5, exclusive ors style bytes at offsets 6 and 7 with candidate bytes 258 and 259, tests the first mask bit, and conditionally subtracts a table penalty.
- `score_second_font_style_byte`: Subtracts the current table penalty from d5, tests d4 against mask d3 and candidate byte 259, conditionally subtracts another indexed penalty, then branches to the score continuation.
- `advance_font_score_mask`: Subtracts an indexed table value from d5, doubles d3, increments d6, repeats while d6 is below seven, then copies d5 to d0 and branches to return.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `begin_open_disk_font`: Creates a 286 byte frame, copies eight bytes from the argument, derives a name, looks up an existing font, saves its attributes, locks FONTS with mode minus two, and branches according to lock success.
- `load_disk_font_candidates`: Saves and examines directory and file handles, reads a four byte header and 260 byte candidate blocks, allocates candidate storage based on the count, optionally scores an existing font, and branches into candidate selection.
- `initialize_missing_font_choice`: Clears the score word at frame offset minus 14, sets d3 to minus one, clears d7 and address register a2, then branches to candidate selection.
- `select_and_install_best_font`: Scores each 260 byte candidate, remembers the best index, converts that candidate through a call, and for a font marked 3968 installs its name, flags, list links, use count, and library counters before continuing.
- `discard_unusable_font_candidate`: Passes a0 to a cleanup call, computes the selected candidate as d5 plus 260 times d3, clears its word at offset 256, restores the stack, and branches to selection cleanup.
- `cleanup_diskfont_selection`: Clears the selected candidate marker, releases allocated buffers and handles through six calls when selection is finished, optionally closes a distinct existing font, restores saved registers and frame, and returns the saved result.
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
- `copy_library_c_string`: Loads destination a1 and source a0 from the stack, copies bytes while advancing both pointers until the copied source byte is zero, then returns.
- `seek_library_string_end`: Saves d2, loads a0 and d2 from stack arguments, advances a0 while its current byte is nonzero, and branches to the continuation when the terminator is found.
- `append_library_string`: Saves d2 and a0, calls the library string copy entry, removes two arguments from the stack, restores d2, and returns.
- `measure_library_c_string`: Loads a0 from the stack, clears d0, advances a0 and increments d0 for each nonzero byte, then branches when the terminator is reached.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `compare_library_strings`: Loads two string pointers, compares corresponding bytes while advancing both, continues until a mismatch or source terminator, and clears d0 when the strings match completely.
- `return_string_order_minus_one`: Reloads the differing byte through a0, backs a1 up by one and points a0 there, compares the bytes, and returns minus one in d0 when the first is greater before branching to exit.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `find_character_forward`: Loads the string pointer and target byte from the stack, reads each byte into d1, returns the current a0 in d0 when it matches, and branches elsewhere on zero or mismatch.
- `advance_character_search`: Increments a0 by one and branches back to the library character comparison path.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `find_character_backward`: Saves d2 and d3, measures the string, starts a0 at its last byte, scans backward while within the original base, returns the matching address in d0, and otherwise follows the not-found path.
- `decrement_a0_then_branch`: Subtracts one from address register a0, then branches to the library continuation without returning or calling another routine.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `try_two_library_tags`: Saves d2 and d3, calls the library lookup with constants 47 then 58, and returns the original d2 value if both fail.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `invoke_zero_vector_with_a0`: Saves d0, d1 and a0 on the stack, calls the library vector at zero, removes twelve stack bytes and returns.
- `invoke_vector_224_with_a0`: Pushes a0, calls the library vector at decimal 224, removes four stack bytes and returns to its pointer-based caller.

### Jump Machine (1987)(Kingsoft).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_runtime_display_buffers`: Disables interrupts, clears 6000 longwords, copies eight words and 6000 longwords, calls two routines around a beam check, waits for input, then enables interrupts.
- `update_64_projected_points`: Processes 64 indexed points, subtracting five from depths, regenerating expired entries, computing projected coordinates, clipping them, drawing visible pixels and storing transformed coordinates.
- `randomize_point_slot_d4`: Uses d4 as a word index, requests ranges 256 and 150, subtracts 128 and 75, stores both coordinates, then sets the slot depth to 255.
- `advance_seed_and_scale_random`: For positive d1, doubles the stored seed, conditionally XORs a constant, stores it, divides its low word by d1 and returns the remainder after swapping d0.
- `write_three_plane_pixel_value`: Preserves all general registers, derives a bit from d0 and row from d1, then sets or clears that bit across three planes according to the stored value.
- `clear_three_plane_pixel`: Preserves all general registers, calculates a planar pixel from d0 and d1, clears its bit at offsets zero, 8000 and 16000, then returns.
- `install_copper_planes_and_dma`: Writes three pairs of advancing bitplane pointers into two copper structures, installs the second copper list, enables DMA with value 33152 and returns.

### Jump Machine (1987)(Kingsoft).adf:spiel (raw code file, load address unknown)

- `run_game_session_and_cleanup`: Allocates fixed memory, opens and closes two libraries, loads game assets, drives the main input and state flow, restores vectors, frees memory and returns.
- `prepare_screen_and_wait_button`: Clears gameplay fields, calls eleven setup routines, loads one resource, passes 150 in d1, then waits for CIAA bit seven to press and release.
- `prepare_dual_assets_and_wait_button`: Clears gameplay and auxiliary fields, calls eleven routines, loads two resources, passes 150 in d1, then waits for CIAA bit seven to press and release.
- `prepare_level_assets_and_wait_button`: Clears gameplay fields, calls ten routines, loads two level resources, passes 150 in d1, then waits for CIAA bit seven to press and release.
- `set_twin_control_triplets`: Writes byte values 241, 214 and 249 into matching offsets zero, one and two of the two structures addressed by a0 and a1.
- `dispatch_menu_key_actions`: Clears an input flag, polls input, dispatches key values to ten read or write operations with offsets zero through sixteen, or resets four game state values.
- `read_four_bytes_at_file_offset`: Opens a file in mode 1005, seeks to the d0 offset from the end, reads four bytes into the state buffer, closes it and delays 120 units.
- `write_four_bytes_at_file_offset`: Opens a file in mode 1005, seeks to the d0 offset from the end, writes four state bytes, closes it and delays 250 units.
- `blit_11_rows_to_destination`: Waits for the blitter, preserves a0 and a1, assigns source and destination pointers, sets modulos, control words, full masks and size 1409, then returns.
- `call_delay`: Wrapper that calls the dos library function Delay and returns its result to the caller.
- `install_keyboard_interrupt_vector`: Disables interrupts, saves the existing level two vector, installs a replacement vector, enables interrupts with value 49152 and returns.
- `restore_keyboard_interrupt_vector`: Disables interrupts, restores the saved level two vector, enables interrupts and returns; following keyboard interrupt instructions are unreachable from this entry.
- `edit_and_store_high_score`: Prepares the score screen, selects an insertion slot by score, accepts keyboard editing, stores the score and eight entered bytes, writes the table and restores display state.
- `shift_record_group_36_to_48`: Copies three longwords from a0 offsets 36, 40 and 44 into offsets 48, 52 and 56, respectively, then returns.
- `shift_record_group_24_to_36`: Copies three longwords from a0 offsets 24, 28 and 32 into offsets 36, 40 and 44, respectively, then returns.
- `shift_record_group_12_to_24`: Copies three longwords from a0 offsets 12, 16 and 20 into offsets 24, 28 and 32, respectively, then returns.
- `copy_record_head_to_offset_12`: Copies three longwords from a0 offsets zero, four and eight into offsets 12, 16 and 20, then returns before the following unreachable input code.
- `render_five_decimal_digits`: Sets the output column to thirteen, repeatedly divides d0 by 10000, 1000, 100 and 10, stores five digit values and calls the digit renderer.
- `wait_for_input_flag_then_clear`: Loops while the input byte is zero, clears that byte once it becomes nonzero, and returns without touching any registers explicitly.
- `wait_input_or_button_and_set_mode`: Reads CIAA port A until input arrives or bit seven clears, then clears the input flag and sets the mode byte according to the button path.
- `render_five_score_rows`: For five score records, renders the leading longword, then iterates through eight following bytes from column four while advancing each row position constant.
- `store_character_and_blit_glyph`: Preserves d0 through d7 plus a0 and a1, optionally stores the selected byte, computes glyph and screen pointers, then performs five blits with fixed strides.
- `blit_score_digit_five_planes`: Preserves d0 through d7 plus a0 and a1, computes digit and destination pointers from three state values, performs five blits with fixed strides, then restores registers.
- `build_object_pointer_list`: Builds fifteen cumulative pointers, clears the longword at each target, toggles bits 14 and 15 of one word, clears three states and copies two trailing bytes.
- `tick_four_audio_channels`: Increments the audio tick, branches to sequence advancement when it reaches the limit, otherwise calls the channel updater for each enabled channel and continues onward.
- `apply_audio_channel_effect`: Examines effect bytes in the a6 channel state, calls pitch helpers, adjusts period within 113 to 856, and writes resulting period or volume values through a5.
- `raise_channel_volume_to_64`: Adds d0 to the word at a6 offset 18, caps it at 64, writes the result to a5 offset eight and returns.
- `lower_volume_or_advance_audio`: Masks d0 to four bits, subtracts it from channel volume and clamps at zero; later unreachable entry code advances audio sequence state and programs four channels.
- `configure_audio_sample_channel`: Loads sample and channel fields through a0, a3, a5 and a6, configures DMA and audio parameters, applies effect modes, and returns updated d0 and d1 state.
- `play_channel0_sample_762_words`: Disables audio channel zero, sets its pointer, length 762, period 408 and volume 64, reenables it, delays 101 iterations and clears its interrupt request.
- `play_channel1_sample_410_words`: Disables audio channel one, sets its pointer, length 410, period 1608 and volume 64, reenables it, delays 101 iterations and clears its interrupt request.
- `play_channel1_sample_1481_words`: Disables audio channel one, sets its pointer, length 1481, period 808 and volume 64, reenables it, delays 101 iterations and clears its interrupt request.
- `play_channel2_sample_7342_words`: Disables audio channel two, sets its pointer, length 7342, period 354 and volume 64, reenables it, delays 101 iterations and clears its interrupt request.
- `disable_channel0_on_interrupt`: Reads INTREQR into d0, tests bit seven, writes one to DMACON when set, and returns without modifying the channel otherwise.
- `disable_channel1_on_interrupt`: Reads INTREQR into d0, tests bit eight, writes two to DMACON when set, and returns without modifying the channel otherwise.
- `disable_channel2_on_interrupt`: Reads INTREQR into d0, tests bit nine, writes four to DMACON when set, and returns without modifying the channel otherwise.
- `cycle_level_digit_and_redraw`: Disables display state, calls six routines, loads a resource, cycles an ASCII byte from zero through three, reenables display state and returns.
- `reset_score_round_and_collision`: Clears the score, sets three round values to one, writes collision control value 61440, stores 50 in a timing field and returns.
- `render_score_with_10000_divisor`: Loads divisor 10000 into d3, the score into d2 and a destination into a3, then calls the shared decimal renderer and returns.
- `render_round_with_100_divisor`: Loads divisor 100 into d3, the round value into d2 and its destination into a3, then calls the shared decimal renderer and returns.
- `render_bonus_with_100_divisor`: Loads divisor 100 into d3, the bonus value into d2 and a distinct destination into a3, then calls the shared decimal renderer and returns.
- `render_decimal_by_divisor_chain`: Repeatedly divides d2 by d3, sends each quotient through d0 to the glyph copier, advances a3, divides d3 by ten and stops when d3 becomes zero.
- `copy_digit_to_five_bitplanes`: Selects glyph data using d0 times 90, then copies nine alternating bytes into column positions across five planes separated by 8000 bytes.
- `load_title_graphics_and_finalize`: Calls a preparation routine, loads the referenced title graphics into its destination, delays with d1 equal to 150, then calls three display routines and returns.
- `format_round_as_three_digits`: Divides the round value by 100 and ten, writes three ASCII digits at a0 offsets two through four, then calls the file loader with two fixed buffers.
- `load_level_metadata_chunk`: Formats a three-digit level name, loads its data, scans up to 256 longwords for a marker, extracts four fields when found, then calls three display routines.
- `clear_32_spaced_words`: Starting at a4, clears 32 words separated by four bytes using d7 as the loop counter, then returns to one of six callers.
- `reset_gameplay_state_and_counters`: Clears twenty gameplay fields, sets values one, 128 and 79, calls four initialization routines and three numeric renderers, then returns.
- `reset_primary_object_state`: Calls one reset routine, clears ten fields, sets values one, 128 and 218, then calls pointer and geometry update routines before returning.
- `load_file_up_to_65535_bytes`: Preserves a0 and a1, opens the a0 filename in mode 1005, reads up to 65535 bytes into a1, closes the file and returns.
- `write_60_byte_score_file`: Preserves a0 and a1, opens the a0 filename in mode 1006, writes 60 bytes from a1, closes the file and returns.
- `write_primary_sprite_control_bytes`: Uses a 264-byte record selected by d5, derives parity and half-position from d0, then writes mirrored four-byte control fields at offsets zero and 132.
- `write_secondary_sprite_control_bytes`: Uses a 144-byte record selected by d5, derives parity and half-position from d0, then writes mirrored four-byte control fields at offsets zero and 72.
- `set_secondary_copper_sprite_pointers`: Selects a 144-byte record, splits its base and base-plus-72 addresses into high and low words, and stores both pointer pairs in a copper structure.
- `set_primary_copper_sprite_pointers`: Selects a 264-byte record, splits its base and base-plus-132 addresses into high and low words, and stores both pointer pairs in a copper structure.
- `write_enemy_sprite_control_bytes`: Uses a 264-byte enemy record selected by d5, derives parity and half-position from d0, then writes mirrored control fields at offsets zero and 132.
- `set_enemy_copper_sprite_pointers`: Selects a 264-byte enemy record, splits its base and base-plus-132 addresses into high and low words, and stores both pointer pairs for copper use.
- `copy_8000_bytes_to_display`: Loads source into a0, destination into a1 and byte count 8000 into d0, calls the shared copy operation and returns.
- `copy_32_palette_words_spaced`: Copies 32 consecutive words from a0 into destinations addressed by a1 at four-byte intervals, using d7 as the counter, then returns.
- `install_vblank_interrupt_vector`: Disables interrupts, saves the existing level three vector, installs a replacement vector, enables interrupts with value 49152 and returns.
- `restore_vblank_interrupt_vector`: Disables interrupts, restores the saved level three vector, enables interrupts and returns; the extensive interrupt service code after that return is unreachable from this entry.
- `update_secondary_object_and_pointers`: Calls four routines in sequence to update secondary motion, animation index, sprite control bytes and copper pointers, then returns to its sole caller.
- `move_secondary_object_with_bounds`: Initializes a sprite record once, updates horizontal and vertical positions from four velocity fields, then resets state if coordinates leave 110 to 450 or 38 to 254.
- `clear_secondary_object_state`: Clears eight longword fields covering initialization, four movement components, animation state and both coordinates, then returns to one of three callers.
- `advance_six_tick_four_frame_counter`: Increments a tick longword, resets it after six, advances a frame longword, resets that after four and returns.
- `read_collision_and_trigger_audio`: Reads the collision register, selects timer value five or 50 from bit nine, sets state flags from bits ten and eleven, optionally calls the channel two sound routine.
- `rotate_palette_range_every_nine_ticks`: Increments a counter and returns through eight; on the ninth call it resets the counter and rotates spaced words between the configured start and end indices.
- `arm_completion_after_probe_13`: When the pending byte is set and object state is zero, calls a probe, requires d7 equal to thirteen, clears two flags and sets the completion byte.
- `collect_item_and_spawn_mover`: When object state is zero and probe d7 equals fifteen, clears five-plane bytes, adds 100 score, decrements items, plays audio, loads movement data and advances its index.
- `decode_joy1dat_movement_actions`: Reads JOY1DAT, masks movement bits, updates movement state, coordinates and flags, invokes collision checks, and advances indexed position tables according to the selected direction.
- `check_position_offset_24`: Loads two position values into d0 and d1, subtracts 123 and 24, multiplies d1 by 40, calls the bitmap test, then returns.
- `check_alternate_position_23`: Loads alternate position values into d0 and d1, subtracts 123 and 23, multiplies d1 by 40, calls the bitmap test, then returns.
- `check_position_offset_23`: Loads the primary position values into d0 and d1, subtracts 123 and 23, multiplies d1 by 40, calls the bitmap test, then returns.
- `read_five_plane_pixel_value`: Converts d0 into a byte address and bit index, tests that bit across five planes at 8000-byte intervals, and returns the combined value in d7.
- `install_five_plane_copper_pointers`: Writes five bitplane addresses separated by 8000 bytes into copper pointer fields, loads COP2LCH, triggers COPJMP2, and returns.
- `prepare_five_image_plane_addresses`: Stores a header value, writes five a1 addresses separated by d0 into a pointer array, calls three image preparation functions, and returns.
- `convert_32_packed_color_words`: Reads 32 groups of three bytes from eight bytes beyond a stored pointer, combines selected nibbles into words, writes them sequentially, and returns their base in a0.
- `parse_image_body_metadata`: Follows relative chunk pointers, checks the body marker, stores chunk addresses, limits plane count to six, calculates row bytes, and records size flags in d3.
- `decode_planar_body_rows`: Walks body data, selects plane destinations, optionally invokes an extra destination callback, and expands literal or repeated byte runs while tracking the remaining row width.
