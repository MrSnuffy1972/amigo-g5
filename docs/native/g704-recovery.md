# Game 704 (graham taylor soccer challenge (1992)(krisalis software)(m5)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00704). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1828256 top-level bytes in 34 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 33 of 33 units identical (bytes and relocations), 70 raw-word lines |
| Functions named and described | pass, 316 of 316 named (0 author symbols), 316 of 316 described (115 by rule, 141 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2182 of 2183 (99.95%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4500 of 4520 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1998 |
| code | 15034 |
| data | 16012 |
| padding | 652 |
| unused | 1794560 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Graham Taylor Soccer Challenge (1992)(Krisalis Software)(M5)[cr CSL](Disk 1 of 2).adf:bootblock | 1 | 176 | 13 |
| Graham Taylor Soccer Challenge (1992)(Krisalis Software)(M5)[cr CSL](Disk 2 of 2).adf:bootblock | 1 | 163 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 745 | 72 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1358 | 78 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 34 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 879 | 53 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 61 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 175 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 561 | 31 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 4 |

## Cases handled

- runtime segment an address: 374 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 727 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 31 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 441 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 342 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-fresh-click): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (38 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (25 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (36 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (36 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (38 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (38 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (38 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (38 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (30 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (7 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (43 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (20 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (13 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (39 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (53 bytes change between runtime segment an address (play-rs-fresh-click) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (53 bytes change between runtime segment an address and runtime segment an address (play-rs-fresh-click)): both forms recovered; writer: not identified statically (indirect store)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Graham Taylor Soccer Challenge (1992)(Krisalis Software)(M5)[cr CSL](Disk 1 of 2).adf:bootblock

- `load_disk_block_and_relocate`: Boot-block entry that issues a disk read request with a fixed length and offset, into a buffer placed 256 bytes past a computed address.
- `store_slots_and_copy_block`: Stores three addresses into a fixed memory slot in turn, calling one unnamed routine after each store.
- `call_and_return_second_result`: Calls one unnamed routine, then calls another and returns its 16-bit result.
- `copy_words_by_count`: Copies a run of 16-bit words from a source pointer to a destination pointer, with the count taken from a register.
- `write_text_marker_by_flag`: Writes one of two four-character text markers, FAT0 or FAT1, chosen by one bit of a global value.
- `detect_refresh_rate_hz`: Resets the CIA port and timer registers, then reads a counter from two CIA bytes and returns fifty or sixty depending on whether it is below a threshold.
- `wait_until_status_byte_clear`: Repeatedly checks a status byte at a fixed offset from a base register and returns minus one once its top bit is clear.
- `build_ram_marker_records`: Clears a block of about 188 bytes, writes the text markers RAMC and RAMF into it, and loops over values from an unnamed routine.
- `find_list_node_with_bit`: Walks a linked list from a pointer at a fixed offset of a base register and stops at the first node whose stored word has the bit selected by a register set, or at the end of the list.
- `walk_list_until_bit_set`: Walks a linked list from the pointer passed in an address register and stops at the first node whose stored word has the bit selected by a register set, or at the end of the list.
- `store_tagged_nibble_value`: When a flag byte is zero, stores a longword combining a nibble-derived value with the two-character tag CP and returns.
- `store_tagged_word_value`: Copies a longword from one pointer to another, and stores a longword combining the input word with the two-character tag CP into a structure field.
- `load_block_then_call_code`: Sets up an I/O request that reads a 4096-byte block into a fixed address and sends it through the library's do-I/O entry.

### Graham Taylor Soccer Challenge (1992)(Krisalis Software)(M5)[cr CSL](Disk 2 of 2).adf:bootblock

- `initialize_boot_sequence`: Sets up hardware registers, performs a memory copy of a code block, and manages several memory markers.
- `store_slots_and_copy_block_2`: Writes three successive addresses into one fixed memory slot, calling an unnamed routine after each write.
- `fetch_word_from_memory`: Returns a 16-bit word from a memory location.
- `copy_memory_block`: Copies a specified number of 16-bit words from a source pointer to a destination pointer.
- `write_text_marker`: Writes a four-character text marker to a memory location based on a bit in a global variable.
- `detect_refresh_rate_hz_2`: Resets the CIA-A and CIA-B port and timer registers, then reads a counter from two timer bytes and returns 50 or 60 depending on whether it is below a threshold.
- `verify_memory_consistency`: Loops until a byte at a specific offset changes or a value in another location becomes negative.
- `populate_marker_table`: Clears a block of memory, writes text markers, and populates a table with values from a linked list.
- `search_linked_list_bit`: Walks a linked list until a specific bit is found set within a word in each node.
- `traverse_linked_list`: Iterates through a linked list as long as the current node pointer is not null and a bitwise condition is met.
- `store_tagged_word`: Checks a global variable and, if zero, constructs a tagged longword using a specific two-character tag and a value derived from a register before storing it into a memory location.
- `store_tagged_nibble`: Copies a longword from one memory location to another and then stores a tagged longword combining a register value with a specific two-character tag into a memory location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `run_event_loop_and_dispatch`: Calls another routine to get a value, subtracts nine hundred ninety-nine from it, doubles it twice, and uses the result as an index into a jump table reached by indirect jsr; loops back while the result is non-negative.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `poll_routine_until_zero`: Calls an unnamed routine once, and if the zero flag is clear, repeats that call while a short value in a data register is nonzero, then returns zero; additional paths copy longwords from a structure field into a buffer, accumulate indexed values, or compare two word fields at offsets 278 and 272 of the structure.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_beq_move_subq_dbra_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then copies d0 to d1, then subtracts 1 from d1, then calls another routine, then loops back while counting down d1, then jumps to another point in the code.
- `process_data_rows_with_counter`: Reads three 16-bit values from the data stream into offsets 272, 274, and 276 of a structure in a5, clears the byte at offset 280, then loops calling another routine once per iteration using the value at offset 272 as the count.
- `frag_bsr_move_st`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a5, then sets the memory at an offset from a5 to all ones.
- `frag_move_add_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a5 to d0, then returns.
- `allocate_chip_memory_block`: Calls another routine to get a size, stores it masked to 14 bits at offset 8 of the structure in a5, computes an aligned address with a 32-byte header, calls a suballocation routine, and if successful stores the resulting pointer at offset 12 plus twice the word at offset 278; on failure it writes 3840 to the COLOR00 hardware register.
- `frag_tst_beq_sf_addq_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then clears the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then returns (2 times in a row).
- `frag_lea_move_clr_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a5, then copies d2 to the memory at an offset from a5, then clears the memory at an offset from a5, then calls another routine, then returns.
- `increment_pointer_and_decrement_counter`: Checks a 16-bit value at offset 270 of a structure; if it is between one and three, it reads a word from a pointer, increments that pointer twice, and decrements the structure value by two; otherwise, it reads a longword from a pointer, increments that pointer, and decrements the structure value by four.
- `read_words_from_stream_buffer`: Saves all data and address registers, checks a 16-bit counter at offset 270 of the structure in a5; if below 4 and nonzero it reads a word from the pointer at offset 4, advances that pointer, calls another routine, and combines two words into d0; otherwise it reads a longword, advances the pointer by 2, decrements the counter by 2, and returns.
- `frag_bsr_movea_move_addq_subq_movem_tst`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to a0, then copies the memory at a0 to d0, then adds 2 to a0, then copies a0 to the memory at an offset from a5, then subtracts 2 from the memory at an offset from a5, then restores saved registers from the stack, then tests d0, then returns.
- `increment_pointer_by_one`: Checks a 16-bit value at offset 270 of a structure; if it is zero, it calls a subroutine, otherwise it reads a byte from a pointer at offset 4 of the structure, increments that pointer by one, and decrements the structure value by one.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `decompress_run_length_encoded_data`: Reads a long offset from a1 and adds it to form a source pointer, then reads two longs from that area, XORing them.
- `frag_move_eor_roxr_bset_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then rotates d0 right through the extend flag by 1, then sets bit 31 of d0, then returns.
- `count_set_bits_in_bitfield`: Clears d2, then loops shifting d0 right by one bit at a time while adding the carry into d2 via addx, decrementing d1 each iteration until all bits are tested.
- `frag_move_addi_bsr_rts`: Short code fragment that copies 5632 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at an offset from a5, then copies 5632 to d1, then copies the memory at an offset from a5 to d2, then adds 11 to the memory at an offset from a5, then calls another routine, then returns.
- `frag_lea_moveq_cmpi_bne_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 63 into d7, then loads 0 into d0, then compares the memory at a0 (advancing a0) with 21057, then branches if the last result was not zero, then compares the memory at a0 with 77, then branches if the last result was not zero, then adds the memory at an offset from a0 to d0, then loops back while counting down d7, then returns.
- `find_table_entry_by_key`: Searches a 64-entry table at fixed address 256 for a 32-bit key matching the value in d0, advancing by 2 bytes per iteration.
- `clear_table_and_validate_chunks`: Clears a table of two thousand nine hundred sixty-nine words at a fixed address, then performs multiple validation checks on memory signatures by searching for ASCII tags 'RAMP', 'RAMC', 'RAMF', and 'RAMD' via another routine.
- `tiny_move_clr_rts`: Small routine of 3 instructions that copies d0 to (a0), then clears (a1), then returns.
- `validate_ramp_tag_and_advance`: Saves a2 on the stack, adjusts pointers, then checks for the ASCII tag 'RAMP' at the current position in a0.
- `frag_move_clr_movea_rts`: Short code fragment that copies d0 to the memory at an offset from a2, then clears the memory at an offset from a2, then copies the top of the stack to a2, then returns.
- `frag_addq_tst_beq_lea_bra`: Short code fragment that adds 4 to a0, then tests the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `write_memory_block`: Writes three specific longwords to memory locations starting at a register pointer, with the third value being a modified version of a data register.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `dispatch_ram_command_with_fallback_2`: Loads a pointer to a fixed table into a5, then compares d1 against the ASCII constant 'RAMC'. If it matches, it saves d0, calls another routine with 'RAMP', and if that succeeds calls yet another routine with 'RAMF' before testing the result.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_st_bsr_sf_rts`: Short code fragment that loads the address of a location in the code into a5, then sets the memory at an offset from a5 to all ones, then calls another routine, then clears the memory at an offset from a5, then returns.
- `dispatch_ram_command_with_fallback`: If d1 does not equal the ASCII constant 'RAMC' it tail-calls another routine with d1 unchanged.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `allocate_block_from_pool`: Allocates a block from a pool whose remaining size is held in a word at a fixed address.
- `frag_tst_bne_movem_lsr_clr_subq_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then saves registers on the stack, then shifts d0 right by 2, then clears the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_tst_beq_movea_bra_rts`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then copies the memory at a1 to a1, then jumps to another point in the code, then returns.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `validate_ram_command_tag`: Loads a base address into a5, pushes two arguments and the ASCII constant for 'RAMP' onto the stack, then calls a sub-routine three times in sequence with tags 'RAMP', 'RAMF', and 'RAMC'. If any call returns non-zero it branches to an error handler; otherwise it restores the original first argument from the stack, discards the pushed values, tests that argument, and returns.
- `initialize_hardware_and_call_handler`: Saves all data and address registers, loads a structure pointer into a6, sets up pointers to CIA-A port A (a fixed address), CIA-B port A (a fixed address), and the custom chip base (a fixed address), places the bitmask a fixed address in d4 and a count of 3 in d7, then calls another routine before restoring all registers.
- `initialize_hardware_and_call_handler_2`: Saves all data and address registers, loads the same structure pointer into a6, sets up identical pointers to CIA-A port A, CIA-B port A, and the custom chip base, places a fixed address in d4 and 3 in d7, then calls another routine before restoring all registers.
- `step_counter_modulo_eleven`: Stores two data registers into a structure, divides a 16-bit count by eleven and stores the quotient and remainder in fields.
- `pulse_control_register_bit`: Writes a sequence of bit operations to a control byte at a fixed offset from a base register: it sets the top bit, clears bit one and sets the high bits, then clears and sets a bit chosen by a counter register.
- `frag_bsr_btst_beq_bra`: Short code fragment that calls another routine (2 times in a row), then tests bit 4 of the memory at a2, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `step_counter_toward_target`: Reads a target value from offset 6 of the structure in a6 and compares it with the current counter at offset 4.
- `frag_bset_rts`: Short code fragment that sets bit 1 of the memory at an offset from a1, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of the memory at an offset from a1, then returns.
- `poll_status_bit_with_limit`: Clears the top bit of a control byte and then a counter-selected bit, then polls a status byte through an unnamed routine up to fifteen times, returning as soon as one bit is clear.
- `frag_move_bsr_lsr_btst_beq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_addq_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then adds 8 to d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies 12888 to d0, then jumps to another point in the code.
- `frag_bclr_moveq_bsr_bset_move_bra`: Short code fragment that clears bit 0 of the memory at an offset from a1, then loads 80 into d0, then calls another routine, then sets bit 0 of the memory at an offset from a1, then copies 2148 to d0, then jumps to another point in the code.
- `frag_move_ori_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then merges 120 into the memory at an offset from a1, then loads 80 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `start_sync_word_transfer`: Copies a pointer from offset 12 to offset 16 of the structure in a6, sets a field at offset 20 to 2, modifies a byte at offset 256 of a1 with masked and shifted bits, then calls another routine.
- `scan_buffer_for_sync_and_copy`: Scans a buffer pointed to by offset 16 of a structure for two consecutive words equal to 17545.
- `merge_masked_words_doubled`: Combines two memory words under a mask: bits from the first word are kept where the mask is set, and bits from the second word are doubled before being merged in.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_trap`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then raises software trap 1.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_move_jmp`: Short code fragment that copies 9984 to the status register, then jumps to another point in the code.
- `initialize_game_system_state`: Disables all interrupts and DMA, zeroes two large memory regions, re-enables DMA with a specific configuration, calls several initialization subroutines to set up display parameters (dimensions 5 by 7), team entity blocks, player attributes, blitter DMA descriptors, and a pseudo-random table seeded from the vertical blank register, then jumps into the main game loop.
- `initialize_team_entity_blocks`: Loops four outer iterations, each reading a count from a table in a5 and iterating that many times over entity slots of stride 90.
- `randomize_player_attribute_blocks`: Loops 15 times, each iteration initializing a 58-byte entity block pointed to by a0.
- `randomize_single_entity_attributes`: Calls a random routine six times to fill fields of the entity block in a0: offset 6 gets modulo 10 plus 64, offsets 2 and 4 each get modulo 2506, offset 7 gets modulo 28 plus 1, offset 8 gets modulo 12 plus 1, and offset 10 is set to a global value minus 16.
- `frag_btst_andi`: Short code fragment that tests bit d0 of d1 (2 times in a row), then masks d2 with 2, then tests bit d1 of d3 (2 times in a row), then tests bit d1 of d0.
- `randomize_entity_attribute_block`: Calls a random-number routine nine times, storing each result (modulo a divisor in d2 plus an offset in d3) as a byte at offsets 16 through 24 of the structure in a0 and duplicating each value ten bytes later at offsets 26 through 34; one call instead stores only bit 0 at offset 25.
- `compute_scaled_table_value`: Doubles the input index, reads a word from a global table at that offset and multiplies it by 1000, calls another routine to get a random value, divides it by a second word from the same table, scales the quotient by 1500 after swapping, adds the two results, and returns the sum in d0.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 19 into d7, then copies 65535 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `initialize_entity_pool`: Sets a global counter to 9, fills 16 bytes with -1, then iterates 29 times over an entity table.
- `initialize_thirty_entity_records`: Calls another routine to obtain a base value, then loops 30 times over a global structure with stride 126 bytes; for each non-negative entry it stores a parity-adjusted value at offset 14, two random values modulo 11 and 27 (each incremented by one) at offsets 12 and 10, and writes a random byte modulo 36 plus 12 and the constant 1 into a secondary table indexed by the entry's first word times 58.
- `process_stack_entries_with_validation`: Saves all registers, pops two values from the stack into a0 and a1, stores a0 to a global variable, clears d6, calls a subroutine that reads from a1, checks if the result is zero and branches accordingly, then calls another subroutine; if its result is negative it clears the byte at a0, restores registers, and returns.
- `frag_move_cmpi_beq_addq_tst_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then compares d0 with 37, then branches if the last result was zero, then adds 1 to d6, then tests d0, then branches if the last result was zero, then copies d0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_lea_tst_bmi_cmp_beq_add`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d0, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was negative, then compares d0 with the memory at a2 (advancing a2), then branches if the last result was zero, then adds 4 to a2, then jumps to another point in the code.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_movea_movem_jsr_moveq_rts`: Short code fragment that copies the memory at a2 (advancing a2) to a2, then saves registers on the stack, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `frag_tst_bmi_st_movem_lea_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then sets a fixed memory address to all ones, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_beq_sf_movem_lea_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_movem_bsr_sf_rts`: Short code fragment that loads the address of a fixed memory address into a0, then saves registers on the stack, then calls another routine, then clears the memory at a0, then restores saved registers from the stack, then returns.
- `frag_lea_movem_tst_bpl_move_neg_bsr_sf`: Short code fragment that loads the address of a fixed memory address into a0, then saves registers on the stack, then tests d0, then branches if the last result was not negative, then copies 45 to the memory at a0 (advancing a0), then negates d0, then calls another routine, then clears the memory at a0, then restores saved registers from the stack, then returns.
- `convert_number_to_ascii_digits`: Divides the word in d0 by 10 twice to extract two decimal digits, checks if the higher digit is zero, and if not recursively calls itself on that digit; then adds 48 to the remaining digit and stores it as an ASCII character through a0, advancing the pointer.
- `round_value_to_hundreds_thousands`: Adds 50 to the long integer in d0, then rounds it to the nearest multiple of 100 by extracting and recombining digit groups via unsigned division and multiplication.
- `round_value_to_tens_hundreds_thousands`: Adds 5 to the long integer in d0, then rounds it to the nearest multiple of 10 by extracting digit groups via division and multiplication.
- `frag_movem_moveq_lea_movea_bsr_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then loads 0 into d1, then loads 1 into d2, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `render_text_with_blitter`: Saves all registers, calls another routine with d0 set to 1, then calls a blit routine that counts characters in a null-terminated string and configures the blitter for ten-character output; afterwards it loads a global pointer, adds offset 160 to it, zeroes d1, and branches to a shared drawing helper before restoring registers.
- `search_table_for_matching_word`: Scans a table of 29 entries starting at a fixed address, each entry spaced 126 bytes apart, reading a 16-bit value from offset 0 of each entry.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_lea_moveq_tst_bmi_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 29 into d7, then tests the memory at a0, then branches if the last result was negative, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then loads 255 into d0, then restores saved registers from the stack, then returns.
- `frag_moveq_move_clr_dbra_movea_movem_rt`: Short code fragment that loads 125 into d7, then copies a0 to the stack, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then copies the top of the stack to a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `frag_movem_bsr_tst_bmi_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then tests d0, then branches if the last result was negative, then copies 65535 to the memory at a0, then restores saved registers from the stack, then returns.
- `initialize_coppper_and_blitter_dma`: Writes a source address and length into chip RAM at offset 523ba, then fills seven consecutive four-word blocks starting at the next offset with another address and value.
- `frag_move_bsr_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then calls another routine, then copies the top of the stack to d0, then returns.
- `store_word_pairs_at_stride_intervals`: Stores the low and high 16-bit halves of d0 into four consecutive global word locations starting at offset 5239a.
- `frag_jsr_tst_beq_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then returns.
- `copy_pending_bytes_to_buffer`: Tests a global pointer; if it is nonzero, clears the pointer and copies four individual bytes from a fixed source buffer into offsets 0, 40, 80, and 120 of the structure pointed to by that global pointer.
- `update_sprite_pattern_data`: Computes a chip-RAM address from two global indices multiplied by 1280 plus a base offset, stores four bytes at offsets 0, 40, 80, and 120 into a local buffer, increments a global counter masked to three bits, and every eighth invocation inverts a toggle byte.
- `frag_addi_sf_move_ori_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then clears a fixed memory address, then copies the status register to the stack, then merges 1792 into the status register, then calls another routine, then copies the top of the stack to the status register, then returns.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `blit_character_font_data`: Counts characters in a null-terminated string pointed to by a0, computes padding to reach ten characters, then configures the blitter with fixed control and modulo registers.
- `frag_movem_bsr_rts_6`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_7`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_moveq_tst_beq_addq_bra`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then loads 0 into d4, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d4, then jumps to another point in the code.
- `compute_sprite_draw_parameters`: Pops a pointer from the stack into a0, then adjusts coordinate registers d0 and d1 by halving d4 and subtracting intermediate values to compute screen offsets.
- `frag_movem_move_moveq_tst_beq_addq_bra_2`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then loads 0 into d4, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d4, then jumps to another point in the code.
- `compute_rle_decode_parameters`: Pops a pointer from the stack into a0, halves d4 and uses it along with d0 and d1 to compute adjusted coordinate offsets through a series of subtractions and additions.
- `frag_movem_bsr_rts_8`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `measure_and_pad_text_string`: Counts the length of a null-terminated string pointed to by a0 in a loop, then shifts the count right by one.
- `render_text_line_loop`: Computes a source pointer offset by multiplying a row index by 1280, calls an external routine, then loops up to 39 times reading bytes from a text buffer and rendering each printable character (space through underscore) by calling two sub-routines that draw masked sprite rows at positions derived from the character code shifted left by five.
- `clear_masked_sprite_rows`: Loops eight times over a structure pointed to by a1 with stride 320 bytes.
- `set_masked_sprite_rows`: Loops eight times over a structure pointed to by a1 with stride 320 bytes.
- `frag_movem_bsr_rts_9`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `measure_string_and_compute_offset`: Counts characters in a null-terminated string at a0 by looping until a zero byte is found, then shifts the count right by one.
- `draw_sprite_with_bit_plane_masks`: Similar to the masked sprite routine but forces the plane count to 4 when it equals 5 and shifts font indices left by 3 instead of 5; reads bytes from a font table via a0, indexes into two chip-RAM tables at the same base address, calls clear-bits-with-mask-table and or-mask-into-planes helpers for each printable character, and iterates up to 39 columns with wrapping.
- `clear_bits_with_mask_table`: Reads eight bytes from a source table in a5, complements each byte, and ANDs the result into four positions (at offsets 0, 40, 80, and 120) within each of eight 160-byte blocks pointed to by a1, clearing selected bits across the entire structure.
- `or_mask_bytes_into_planes`: Loops seven times reading one byte from a source in a4 per iteration, then conditionally ORs that byte into four positions (offsets 0, 40, 80, 120) of each 160-byte block in a1 based on the corresponding bits 0 through 3 of d6.
- `draw_sprite_without_second_mask_pass`: Reads bytes from a font table pointed to by a0, shifts each index left by 3 to address two chip-RAM tables at the same base, calls a single helper routine per character (unlike R5 which calls two), and iterates up to 39 columns with wrapping; exits when a null byte is read from the font data.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `zero_and_write_masked_bytes`: Loops seven times, first zeroing four byte positions (offsets 0, 40, 80, 120) within each 160-byte block in a1 using the sf instruction, then conditionally writes a source byte from a4 into those same positions based on bits 0 through 3 of d6.
- `decode_rle_pixel_run`: Reads bytes from the buffer in a0, decoding each as an RLE run length and pixel value via another routine; for values above 90 it subtracts 32 to form a palette index into a table at global address, then calls two subroutines to OR or AND-Mask shifted pixel data into the bitmap row pointed to by a1.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `shift_and_or_masked_bytes`: Loops seven times reading up to four bytes from a3, shifting each right by the count in d4, and conditionally ORing the result into four positions (offsets 0, 40, 80, 120) of each 160-byte block in a1 based on bits 0 through 3 of d2.
- `clear_with_shifted_inverted_byte`: Loops seven times reading one byte from a3, shifting it right by the count in d4, complementing the result, and ANDing it into four positions (offsets 0, 40, 80, 120) of each 160-byte block in a1 to clear selected bits.
- `frag_move_moveq_tst_beq_addq_bra`: Short code fragment that copies d1 to the stack, then copies a0 to the stack, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `frag_movea_lsr_cmpi_blt_moveq_move_rts`: Short code fragment that copies the top of the stack to a0, then shifts d0 right by 1, then compares d0 with 20, then branches if the comparison was less, then loads 0 into d0, then copies the top of the stack to d1, then returns.
- `frag_moveq_sub_move_rts`: Short code fragment that loads 20 into d1, then subtracts d0 from d1, then copies d1 to d0, then copies the top of the stack to d1, then returns.
- `frag_movem_move_moveq_tst_beq_addq_bra_3`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `frag_move_movea_lsr_cmpi_blt_moveq_move`: Short code fragment that copies d0 to d2, then copies the top of the stack to a0, then shifts d0 right by 1, then compares d0 with 20, then branches if the comparison was less, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_moveq_sub_move_add_movem_rts`: Short code fragment that loads 20 into d1, then subtracts d0 from d1, then copies d1 to d0, then adds d2 to d0, then restores saved registers from the stack, then returns.
- `frag_move_subi_bmi_cmpi_beq_rts`: Short code fragment that copies d1 to the stack, then copies d0 to d1, then subtracts 128 from d1, then branches if the last result was negative, then copies a location in the code to d1, then compares d1 with 32, then branches if the last result was zero, then copies d1 to d0, then copies the top of the stack to d1, then returns.
- `generate_pseudo_random_table`: Reads the VHPOSR hardware register, adds a constant offset, then fills a 64-entry word table by repeatedly multiplying the value by a fixed multiplier, adding one, dividing by 65535, and storing the high word of the quotient at each entry.
- `advance_xorshift_random_state`: Increments a global index by two, masks it to an even value within 128, reads two table entries at offsets plus 46 and plus 108 from that index, XORs them together, stores the result back at the masked index, and returns the new value.
- `initialize_scene_and_dispatch`: Calls several library routines to reset a global variable, configure display parameters with dimensions 6 by 5 and 10 by 7, load graphics data, then performs an indirect jump through a computed address in a jump table scaled by the return value of the last call.
- `initialize_and_dispatch_by_result`: Calls several initialization routines in sequence, passing parameters such as dimensions 10 by 7 and 6 by 5.
- `load_game_with_verification`: Calls two routines, then loads a string pointer and dimensions 10 by 1 into another routine before calling a verification function.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_modulo_seven_adjustment`: Computes an index from D2 by dividing by 4, multiplying by 1461, and adding a table offset; stores 28 or 29 into a global word based on the remainder.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `walk_linked_list_calling_function`: Aligns d0 to an even value and copies it to d1, then loops: tests the long at a0 for negative to exit, pushes a0, loads the first long as a pointer into a0, calls the routine at that address via a jump through a global pointer, restores the saved a0, increments d1 by 2, advances a0 by 4 bytes and branches back; on exit it restores registers and returns.
- `frag_movem_st_move_bra`: Short code fragment that saves registers on the stack, then sets a fixed memory address to all ones, then copies a2 to a fixed memory address, then jumps to another point in the code.
- `resolve_movement_target`: Masks d0 to even and clamps it against a global tile coordinate and a table-derived limit, then enters a loop that repeatedly calls find_object_at_tile and lookup_object_by_tile_coordinate to resolve movement targets; when a valid object is found it sets a global flag to 255 and calls several subroutines before returning, otherwise it returns the difference between two tile coordinates shifted right by one.
- `lookup_object_by_tile_coordinate`: Subtracts d1 from d0 to get a difference, masks it to even, halves it, then reconstructs an offset by adding back d1 and doubling the halved value four times (effectively multiplying by 4); uses this offset to index into a pointer table via a1, loads the pointed-to object address into a0, fetches a global structure pointer into a1, and calls an external routine before restoring registers.
- `find_object_at_tile`: Reads a tile coordinate from two global words, right-shifts each by 3, then iterates a 16-byte-per-entry table starting at offset 6 in the structure pointed to by a0.
- `copy_rectangular_word_block`: Reads width from byte 3 of a2 and height from byte 2 of a2 (each decremented by 1), then uses nested dbra loops to copy eight words per iteration from the source in a3 to the destination in a4, advancing both pointers by 8 bytes each inner step.
- `apply_bitmask_to_word_rows`: Masks 64-bit values stored as four-word rows by testing each bit against a target nibble and applying AND masks from a lookup table, calling a function pointer on match.
- `frag_movem_moveq_tst_beq_addq_bra`: Short code fragment that saves registers on the stack, then loads 1 into d6, then tests the memory at a2 (advancing a2), then branches if the last result was zero, then adds 1 to d6, then jumps to another point in the code.
- `frag_sub_lsr_add_movem_rts`: Short code fragment that subtracts d6 from d2, then shifts d2 right by 1, then adds d2 to d0, then restores saved registers from the stack, then returns.
- `frag_move_moveq_cmpi_beq_addq_bra`: Short code fragment that copies a1 to the stack, then loads 0 into d7, then compares the memory at a1 (advancing a1) with 65535, then branches if the last result was zero, then adds 1 to d7, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_input_event_queue`: Calls a routine to obtain two word values stored into globals, computes an offset by multiplying one value by 1280 and adding the other, then loads a base pointer from a global address table.
- `frag_tst_beq_subq_clr_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then subtracts 1 from a1, then clears the memory just below a0 (moving a0 down), then calls another routine, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `copy_bytes_from_global_buffer`: Reads a word count from a global variable, clears a byte at a0, calls another routine, then loads the address of a global byte buffer into a0; it loops d7 times copying one byte from that buffer to the destination in a4 using dbra, then restores registers and returns.
- `frag_bsr_moveq_jsr_movem_rts`: Short code fragment that calls another routine, then loads 255 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `clear_interleaved_byte_fields`: Loops (d3 minus 1) outer iterations, each time clearing four bytes at offsets 0, 40, 80, and 120 from a base pointer in a5, advancing the base by 160 bytes per inner iteration over 8 passes, then incrementing the base by 1 between outer iterations; restores a5 and returns.
- `scatter_bytes_to_interleaved_fields`: Calls another routine, shifts d5 left by 3 and adds it to a2 to form a source pointer, then loops 8 times: reads one byte from the source, tests bits 0 through 3 of d2 to decide whether to store that byte at offsets 0, 40, 80, or 120 from a1, advances a1 by 160 bytes each iteration and the source by 1; calls another routine at the end before restoring registers and returning.
- `clear_seven_structures`: Calls another routine, then loops seven times clearing bytes at offsets 0, 40, 80, and 120 of successive structures pointed to by a1, advancing the pointer by 160 bytes each iteration.
- `frag_movem_jsr_moveq_movea_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then loads 0 into d1, then loads 0 into d2, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `run_nibble_comparison_loop`: Saves registers, calls a routine four times in sequence (each computing nibble differences between two buffers), then tests a global byte; if nonzero it branches back to repeat the cycle, otherwise it restores registers and returns.
- `compute_nibble_differences`: Loops fifteen times reading two 16-bit words from buffers in a1 and a0, extracting four nibbles from each word, computing the difference between corresponding nibbles of the two values into a signed table at a3, and storing three masked nibble fields from the second value into an unsigned table at a2.
- `apply_deltas_and_pack_words`: Tests a global byte; if nonzero and another global counter is positive, decrements that counter and returns.
- `unpack_bitstream_literal_or_copy`: Reads a two-bit selector from the packed bitstream via another routine and branches on whether it is less than 2 or equal to 3.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `read_bitstream_with_branching`: Reads a two-bit value from the packed bitstream via another routine, then branches based on whether it is less than 2 or equal to 3; if less than 2 it loops back to read again, otherwise it reads an eight-bit value followed by a twelve-bit value and jumps to a shared exit path.
- `unpack_bitstream_into_buffer`: Adds 9 to a count in d1 and advances d2 by 2, then calls a bit-reading routine.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `process_status_conditional_2`: Tests a long value in a global variable; if it is zero, returns immediately with negative eight in d0.
- `range_check_and_call`: Subtracts the value in d3 from -3 and checks whether the unsigned result is less than 4, meaning d3 is in the range -3 to 0.
- `poll_input_and_update_state`: Calls several routines in sequence, checks a byte at offset 34 of the structure in a6 for sign or zero, then loops incrementing a counter byte at offset 0 of that structure until it reaches 11, calling additional routines each iteration and branching on comparison results to either continue looping or return early.
- `frag_lea_move_andi_divu_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a4, then loads the address of a location in the code into a6, then copies an address to d4, then masks d2 with 65535, then divides d2 by 11 (unsigned), then returns.
- `frag_move_swap_rts`: Short code fragment that copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then copies d2 to the memory at an offset from a6, then swaps the halves of d2, then copies d2 to the memory at a6, then returns.
- `reset_structure_and_loop_counter`: Loads values from offsets 2, 20, 0, and 18 of the structure in a6 onto the stack, replaces offset 2 with the value at offset 38, sets offset 20 to 5632, clears the byte at offset 0, then calls two routines in sequence; if both succeed it increments the counter at offset 0 and wraps it back to zero when it reaches 11, clears offset 1, restores registers from the stack, and calls one more routine before returning.
- `validate_direction_against_flags`: Tests whether d3 is negative; if non-negative it compares d3 against four long values at offsets 46, 50, 54, and 58 of the structure in a6, setting d7 to 3 through 6 accordingly.
- `initialize_disk_drive_command_block`: Copies a long from offset 24 of the structure in a6 to offset 28 and stores 2 at offset 32, then calls another routine.
- `poll_flag_with_retries`: Loops up to twenty times calling another routine with 32768 in d0, then tests bit 1 at offset 31 of the structure in a4; if set it writes 2 to offset 156 and 16384 to offset 36 and returns.
- `modify_device_register_byte`: Calls another routine to obtain a byte value, then reads the byte at offset 256 of the structure pointed to by a1.
- `copy_block_from_stream`: Sets a status byte at offset 1 of the structure in a6 to -1, computes a destination address by multiplying the byte at offset 0 of that structure by 512 and adding it to a base pointer at offset 38.
- `frag_move_bra`: Short code fragment that copies 512 to d5, then jumps to another point in the code.
- `scan_chunk_and_copy_pixels`: Scans through a table of 16-bit entries looking for a specific sentinel value, then calls another routine to produce pixel data which is copied into a buffer at offset 2 of the structure in a6.
- `merge_masked_long_pair`: Returns a bitwise combination of two longs: bits selected by the mask argument are taken from one long, combined with the masked bits of the other long shifted left by one.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 12888 to d0, then calls another routine, then returns.
- `toggle_register_bit_and_call`: Reads a byte from offset 256 of the structure in a1, clears its least significant bit by masking with two fifty-four, stores it back, then increments the value by one and stores it again to the same offset.
- `frag_sf_move_lsr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_andi_addq_rts_2`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 224, then adds 8 to d0, then copies d0 to the memory at an offset from a1, then copies 130 to the memory at an offset from a1, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then calls another routine, then returns.
- `frag_move_bsr_sf_lsr_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then clears a fixed memory address, then copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then returns.
- `poll_disk_until_sector_match`: Calls several routines to toggle register bits and check a flag at offset 18 of the structure in a6.
- `frag_move_andi_ori_bclr_nop_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 253, then merges 122 into d0, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.
- `frag_move_andi_ori_bclr_nop_rts_2`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 253, then merges 120 into d0, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.
- `frag_move_tst_bne_bsr_st`: Short code fragment that copies d0 to the stack, then tests an indexed entry from a6, then branches if the last result was not zero, then calls another routine, then sets an indexed entry from a6 to all ones.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_word_data`: This range consists entirely of zero-valued words decoded as no-op ori instructions; it is a data table rather than executable code, clearing nothing and calling nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_move_nop_rts`: Short code fragment that clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.
- `frag_move_andi_ori_bclr_nop_rts_3`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 253, then merges 120 into d0, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_zero_word_data_2`: This range consists entirely of zero-valued words decoded as no-op ori instructions; it is a data table rather than executable code, performing no operations or calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_move_nop_rts_2`: Short code fragment that clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.
- `toggle_bit_and_poll_flag`: If the flag at offset eleven plus an index in d7 of the structure in a6 is zero, calls another routine, sets that flag to two fifty-five, clears bit d7 in the byte at offset two fifty-six of a global pointer, calls a third routine, then loops up to twenty times calling a fourth routine and returns early if bit five of the byte it points to via a2 is clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_words_only`: This range consists entirely of zero-valued data words that decode as no-op instructions; it is a data table referenced by address rather than executable code, performing no operations or calls.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_bit_and_poll_status`: Clears the bit indexed by d7 in the byte at offset 256 from a1, calls another routine, then enters a retry loop up to 20 times calling a subroutine and checking whether bit 5 of the byte pointed to by a2 is set, returning when it is.
- `pulse_control_byte_and_wait`: Rewrites a control byte with a fixed set of bits and rewrites it again from its previous value, then calls an unnamed routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_operations`: Contains sixteen sixteen-bit words that decode as no-op ori.b instructions targeting data registers, each performing a bitwise OR with zero which leaves the register unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_byte_and_delay_loop`: Stores the low byte of d0 into the byte at offset 256 from a1, then stores a masked-and-ORed variant of that byte to the same offset, calls another routine, and executes a 20-iteration countdown loop calling a subroutine each pass before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_no_operations`: Contains sixteen sixteen-bit words that decode as no-op ori.b instructions targeting data registers, each performing a bitwise OR with zero which leaves the register unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bsr_moveq_dbra_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then calls another routine, then copies d7 to the stack, then loads 19 into d7, then copies 35796 to d0, then calls another routine, then loops back while counting down d7, then copies the top of the stack to d7, then copies the top of the stack to d0, then returns.
- `rewrite_control_byte_bit_mask`: Rewrites a control byte at a fixed offset from a base pointer four times with bitwise masks and sets, ending with a fixed set of bits.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: This range contains fifteen sixteen-bit words of zero-valued data, not executable instructions; each word is decoded as a no-op on a data register but serves as raw data referenced by address from other code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_ori_andi_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then merges 120 into d0, then copies d0 to the memory at an offset from a1, then masks d0 with 135, then copies d0 to the memory at an offset from a1, then merges 120 into d0, then copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: This range contains fifteen sixteen-bit words of zero-valued data, not executable instructions; each word is decoded as a no-op on a data register but serves as raw data referenced by address from other code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_andi_ori_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then masks d0 with 135, then copies d0 to the memory at an offset from a1, then merges 120 into d0, then copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_data_table_words`: This range consists entirely of thirteen no-op ori.b immediate-zero-to-data-register instructions, which are actually sixteen-bit data words being misinterpreted as code; it performs no meaningful operation and is most likely a data table referenced by address from other code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.
- `set_disk_motor_and_drive_select`: Clears a byte at an offset computed from a6 and d7, then reads the byte at offset 256 of a1 (CIA-A port A) and sets bit 7 to enable the disk motor.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_zero_data_block`: Contains fifteen no-op byte OR instructions that modify nothing, representing a block of zero-filled data words rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_register_with_bit_toggle`: Writes the low byte of d0 to offset 256 from a1, then writes a modified value with bits forced on and off, clears the bit indexed by d7, writes again, sets that bit, writes once more, then calls a subroutine with value 15036 before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_zero_data_block`: Contains fifteen no-op byte OR instructions that modify nothing, representing a block of zero-filled data words rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bclr_bset_bsr_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then sets bit d7 of d0, then copies d0 to the memory at an offset from a1, then copies 15036 to d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_moveq_rol_cmpi_beq_cmp_bne_dbra_rt`: Short code fragment that loads 3 into d2, then rotates d0 left by 8, then rotates d1 left by 8, then compares d1 with 42, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then loops back while counting down d2, then loads 251 into d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_lea_moveq_bsr_addq_cmpi_ble_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a3, then loads the address of the memory at an offset from a6 into a5, then loads 3 into d7, then calls another routine, then adds 1 to a3, then adds 4 to a5, then adds 1 to d7, then compares d7 with 6, then branches if the comparison was less or equal, then returns.
- `frag_move_bsr_eori_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then exclusive-ors 2 into d0, then copies d0 to the memory at an offset from a6, then calls another routine, then copies the top of the stack to the memory at an offset from a6, then returns.
- `toggle_bits_and_call_subroutines`: Reads a byte from offset 256 of a1, writes modified values with bits set and cleared based on d7 to the same offset, calls three subroutines in sequence, reads a byte from a pointer in a2, conditionally writes 255 or zero through pointers in a3 and a5, and restores the original byte at the end.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_zero_data_block_3`: Contains thirteen no-op byte OR instructions that modify nothing, representing a block of zero-filled data words rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_set_and_restore_bit`: Clears the bit selected by d7 (masked to 0-31) from a byte at offset 256 of the pointer in a1, then calls another routine.
- `process_input_with_flag_checks`: Calls another routine, then checks bit 2 of a global flag byte; if set, calls further routines and loops while bit 4 is set.
- `frag_move_subq_add_clr_rts`: Short code fragment that copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then clears an indexed entry from a6, then returns.
- `frag_move_subq_add_rts`: Short code fragment that copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then copies an indexed entry from a6 to d0, then returns.
- `frag_move_subq_add_rts_2`: Short code fragment that copies d1 to the stack, then copies d7 to d1, then subtracts 3 from d1, then adds d1 to d1, then copies d0 to an indexed entry from a6, then copies the top of the stack to d1, then returns.
- `frag_move_subq_add_addq_rts`: Short code fragment that copies d0 to the stack, then copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then adds 1 to an indexed entry from a6, then copies the top of the stack to d0, then returns.
- `frag_move_subq_add_cmp_rts`: Short code fragment that copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then compares d6 with an indexed entry from a6, then returns.
- `verify_paired_routine_results`: Calls two unnamed routines and compares their results; when they match it calls both again and compares once more.
- `frag_lsr_subq_moveq_move_eor_dbra_and_r`: Short code fragment that shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with d4, then returns.
- `initialize_player_slot_data`: Checks a flag byte at offset 37 of the structure in a6; if clear, it loops four times (indices 3 to 6) writing zero and then 255 to paired bytes at offsets 59+index and 63+index while calling sub-routines that read input from a global state byte.
- `frag_move_ori_bclr_nop_rts`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a1 to d0, then merges 120 into d0, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then copies the top of the stack to d0, then returns.
- `frag_move_ori_rts`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a1 to d0, then merges 120 into d0, then copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_sf_rts`: Short code fragment that clears a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_zero_data_block_4`: Contains fifteen no-op byte OR instructions that modify nothing, representing a block of zero-filled data words rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_move_nop_rts_3`: Short code fragment that clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then copies the top of the stack to d0, then returns.
- `frag_move_ori_rts_2`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a1 to d0, then merges 120 into d0, then copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.
- `frag_st_rts_3`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_sf_rts_2`: Short code fragment that clears a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code_2`: Contains thirteen consecutive ori.b instructions with immediate value zero targeting d0, which are no-ops that modify no flags or registers; this is most likely a data region misidentified as code rather than an executable routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_rts_2`: Short code fragment that copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.
- `frag_st_rts_4`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_sf_rts_3`: Short code fragment that clears a fixed memory address, then returns.
- `process_status_conditional`: Tests a global variable and returns immediately with a negative error code if it is zero.
- `process_disk_chunk_stream`: Calls a scan routine to walk a linked chunk list, checks for sentinel values and returns error codes if conditions fail; then loops reading bytes from a buffer, comparing against a running checksum, incrementing a counter byte at offset 34 of the structure in a6 up to 11, resetting it when the limit is reached, calling additional routines to process each chunk, and returning a status value.
- `scan_chunk_list_for_marker`: Walks a linked structure pointed to by a6 searching through word entries for the sentinel value 17545, processes found chunks via external calls, decrements a retry counter at offset 32 of a6, and returns negative seven when retries are exhausted or a condition on offset 20 is met.
- `frag_move_or_bclr_beq_st_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then copies 8192 to a fixed memory address, then merges d0 into a fixed memory address, then clears bit 1 of a fixed memory address, then branches if the last result was zero, then sets a fixed memory address to all ones, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_movea_adda_rts`: Short code fragment that copies a0 to the stack, then copies an address to a fixed memory address, then copies 40960 to a fixed memory address, then copies a fixed memory address to a0, then copies a0 to a fixed memory address, then adds 13382 to a0, then copies a0 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `save_regs_trigger_trap_rte`: Saves all registers, calls three subroutines, stores 255 to a global flag, disables custom interrupts via INTENA, executes a trap instruction, re-enables interrupts, restores registers, clears INTREQ bit 0, and returns via RTE.
- `frag_move_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies 49153 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `frag_sf_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_disk_interrupt_handler`: Saves registers d0 and a0, enables custom interrupts by writing to the interrupt enable register, stores an address into a global vector location, writes control values to the CIAA interrupt control register at offset 3072, reads back from CIAA port A at offset 3328, clears the disk interrupt request bit in the custom interrupt request register, and restores the interrupt enable register before returning.
- `poll_both_joystick_fire_buttons`: Calls a subroutine, then reads the custom joystick data registers for both ports and checks bits 6 and 7 of the CIAA parallel register to clear bit 4 of a status byte at offset 6 in each player structure if the fire button is not pressed.
- `update_scroller_position_and_clamp`: Updates a two-axis scroll position stored at offsets 10 and 12 of the structure in a4 based on input mode: for mode zero it adds joystick-derived deltas from a lookup table, for mode two it applies raw byte deltas from offsets 8 and 9, and for mode one it reads five direction bytes (offsets 1 through 5) against a global lookup table to produce directional movement and a bitmask stored at offset 6.
- `poll_joystick_fire_buttons`: Reads bit 6 of the CIAA parallel response register and compares it to a stored global value, updating a byte at offset 24 from a4 if changed.
- `handle_cia_port_interrupt`: Reads CIAA_PRA at offset 3328 from the custom chip base, tests bit 3; if set it reads CIAA data at offset 3072, sets bit 6 of the drive control register at offset 3584, calls a toggle routine, busy-waits 2048 iterations, clears bit 6 of that register, and writes 8 to the custom interrupt request register before returning via rte.
- `toggle_bit_in_table_slot`: Computes a bit index from the low byte of d0 by inverting and rotating, then stores that index into a global variable and writes 255 or zero into a table entry indexed by it.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `iterate_and_call_table_callbacks`: Loops 256 times over a table of six-byte entries starting at a global address, reading a word from each entry as an index into a byte table.
- `compute_blt_con_and_copy_sprites`: Reads two words from offsets 10 and 12 of a global structure, combines them with constants into a BltCon0-style value stored at two hardware-adjacent addresses.
- `frag_movem_move_moveq_beq_addq_bra`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d7, then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `apply_bitmask_to_bitplanes`: Reads a character code from the stack-popped pointer in a0, subtracts 32 to index into a font table at offset 32 bytes per entry, then loops over rows of the bitplane display.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `blit_and_clear_bitplane_region`: Uses a word from d0 (or a global fallback if negative) as a tile index, sets up BltCon0 to 9F0 and BltCon1 to zero for a copper-friendly blit mode.
- `blit_full_screen_via_copper`: Sets BltCon0 to 9F0, BltCon1 to zero, and writes all-ones to BltAFirst/BLast for a full-width blit.
- `parse_and_dispatch_sprite_entries`: Saves registers d0-d3 and a0-a5, stores two words from the input parameter block into consecutive global variables, then loops while the next word read is non-negative.
- `copy_sprite_pixel_data`: Copies pixel data for sprite entries from a source table into a destination buffer pointed to by a5 plus an offset in d0.
- `copy_interleaved_byte_blocks`: Takes a frame index in d0, doubled twice to form a word offset into a descriptor table of entries each holding a column count byte and a row count byte plus a source offset.
- `initialize_and_load_gtfm_resources`: Calls several sub-routines in sequence: first one with d0 equal to 1, then another setup call with parameters 6, 7, and 4 using a global pointer and a chip-memory address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `iterate_entries_calling_handler`: Calls another routine that returns a pointer in a0, then loops: tests the long at a0 for a negative value to exit, advances a0 by 20 bytes (five longs), pushes it and calls a second routine; if that call returns non-negative it branches back to repeat, otherwise it falls through to return.
- `process_entries_with_tag_check`: Calls another routine returning a pointer in a0, tests the long at a0 for negative to exit, advances a0 by 20 bytes loading five longs into d0-d4, overwrites d4 with an ASCII four-character constant, pushes a0 and calls a third routine; if the result is non-negative it branches back to repeat the loop.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
