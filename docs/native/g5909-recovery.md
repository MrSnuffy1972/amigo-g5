# Game 5909 (fallen angel (1989)(emerald software)[cr vf]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05909). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918998 top-level bytes in 31 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 46 of 46 units identical (bytes and relocations), 48 raw-word lines |
| Functions named and described | pass, 126 of 126 named (0 author symbols), 126 of 126 described (14 by rule, 107 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3443 of 3456 (99.62%) |
| Recovered without load address (counted in proof 1, flagged) | 35568 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4780 of 5058 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 10873 |
| code | 17196 |
| data | 703456 |
| padding | 81 |
| unused | 187392 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Fallen Angel (1989)(Emerald Software)[cr VF].adf:bootblock | 1 | 94 | 6 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load | 1 | 96 | 3 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load | 1 | 96 | 3 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load | 1 | 96 | 3 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load | 1 | 96 | 3 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf | 1 | 25 | 1 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf | 1 | 48 | 2 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf | 1 | 90 | 2 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf | 1 | 131 | 3 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf | 1 | 102 | 1 |
| logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 51 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 78 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 100 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 54 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 377 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 351 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 60 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 467 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 183 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 71 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 81 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 53 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 96 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 307 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 252 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 36 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 61 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 251 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 143 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 31 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 73 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 94 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 758 | 12 |
| Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 576000-576112 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 5 | 1 |
| Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 615424-615600 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 25 | 1 |
| Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 615984-616448 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Fallen Angel (1989)(Emerald Software)[cr VF].adf blocks 1132-1161 (bytes 579584-594944) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Fallen Angel (1989)(Emerald Software)[cr VF].adf blocks 1164-1201 (bytes 595968-615424) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

## Cases handled

- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: custom-format (non-DOS) disk, 1385 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 1836 of the 3564 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: the boot block reads 11264 bytes from disk offset 732160 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 119566 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 119566 PCs the canonical run never executed (not a prefix of it)
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: 16 executed PCs whose RAM was overwritten before any snapshot match its bytes 576112-576208: recovered as a unit run at an address
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: 20 executed PCs whose RAM was overwritten before any snapshot match its bytes 579056-579280: recovered as a unit run at an address
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: 71 executed PCs whose RAM was overwritten before any snapshot match its bytes 577696-578048: recovered as a unit run at an address
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: 104 executed PCs whose RAM was overwritten before any snapshot match its bytes 577984-578448: recovered as a unit run at an address
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: 4 executed PCs whose RAM was overwritten before any snapshot match its bytes 615600-615984: recovered as a unit run at an address
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: 4 executed PCs whose RAM was overwritten before any snapshot match its bytes 595408-595472: recovered as a unit run at an address
- 3237 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 30 first-run image unit(s) in 1 version group(s); 6314 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 576000-576112 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 18 of 112 bytes decode)
- Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 615424-615600 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 82 of 176 bytes decode)
- Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 615984-616448 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 464 bytes decode)
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: 13 logged loads cover 12784 bytes of the image
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: blocks 2-1094 (bytes 1024-560640) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.77)
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: blocks 1097-1099 (bytes 561664-563200) outside the filesystem hold data, not code (opcode density 0.010, entropy 5.88)
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: blocks 1101-1124 (bytes 563712-576000) outside the filesystem hold data, not code (opcode density 0.023, entropy 4.36)
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: blocks 1126-1127 (bytes 576512-577536) outside the filesystem hold data, not code (opcode density 0.016, entropy 5.57)
- Fallen Angel (1989)(Emerald Software)[cr VF].adf blocks 1132-1161 (bytes 579584-594944) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 15360 bytes decode)
- Fallen Angel (1989)(Emerald Software)[cr VF].adf blocks 1164-1201 (bytes 595968-615424) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 19456 bytes decode)
- fallen angel (1989)(emerald software)[cr vf]/Fallen Angel (1989)(Emerald Software)[cr VF].adf: blocks 1204-1374 (bytes 616448-704000) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.11)
- 3 never-loaded region(s), 35280 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Fallen Angel (1989)(Emerald Software)[cr VF].adf:bootblock

- `initialize_boot_disk_io`: Saves all registers, writes disk-related parameters into fields of the Exec base structure in a1 (including task flags, segment addresses for chip memory at a fixed address and fast memory at a fixed address), calls a routine through the Exec library open library vector, then jumps to code at address a fixed address after restoring registers.
- `frag_move_beq_bsr_bra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movep.w) and then falls through into the code that follows, with no return of its own.
- `initialize_disk_io_channels`: Calls another routine, then allocates memory and a signal via the exec library.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load

- `decode_bitstream_to_buffer`: Reads a bit-packed stream from a table via a helper that refills the bit source, decoding variable-length codes into bytes written backward into a buffer at address a fixed address.
- `xor_word_into_global`: Pops a 32-bit value from the stack pointed to by a0, XORs it into a global variable at Amiga custom chip offset 45440 (CIAA), then restores the CCR to interrupt level 1 and returns.
- `count_set_bits_in_word`: Counts the number of set bits in a 32-bit value held in d0 over d1 iterations by shifting right each pass; when the shifted value becomes zero it calls another helper routine to reload or adjust the value, then rotates the carry into accumulator d2 and loops with dbra until all iterations are done.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load

- `decode_bitstream_to_buffer`: Reads a bit-packed stream from a table via a helper that refills the bit source, decoding variable-length codes into bytes written backward into a buffer at address a fixed address.
- `xor_word_into_global`: Pops a 32-bit value from the stack pointed to by a0, XORs it into a global variable at Amiga custom chip offset 45440 (CIAA), then restores the CCR to interrupt level 1 and returns.
- `count_set_bits_in_word`: Counts the number of set bits in a 32-bit value held in d0 over d1 iterations by shifting right each pass; when the shifted value becomes zero it calls another helper routine to reload or adjust the value, then rotates the carry into accumulator d2 and loops with dbra until all iterations are done.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load

- `decode_bitstream_to_buffer`: Reads a bit-packed stream from a table via a helper that refills the bit source, decoding variable-length codes into bytes written backward into a buffer at address a fixed address.
- `xor_word_into_global`: Pops a 32-bit value from the stack pointed to by a0, XORs it into a global variable at Amiga custom chip offset 45440 (CIAA), then restores the CCR to interrupt level 1 and returns.
- `count_set_bits_in_word`: Counts the number of set bits in a 32-bit value held in d0 over d1 iterations by shifting right each pass; when the shifted value becomes zero it calls another helper routine to reload or adjust the value, then rotates the carry into accumulator d2 and loops with dbra until all iterations are done.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf boot-block load

- `decode_bitstream_to_buffer`: Reads a bit-packed stream from a table via a helper that refills the bit source, decoding variable-length codes into bytes written backward into a buffer at address a fixed address.
- `xor_word_into_global`: Pops a 32-bit value from the stack pointed to by a0, XORs it into a global variable at Amiga custom chip offset 45440 (CIAA), then restores the CCR to interrupt level 1 and returns.
- `count_set_bits_in_word`: Counts the number of set bits in a 32-bit value held in d0 over d1 iterations by shifting right each pass; when the shifted value becomes zero it calls another helper routine to reload or adjust the value, then rotates the carry into accumulator d2 and loops with dbra until all iterations are done.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf

- `convert_long_words_to_byte_pairs`: Reads four consecutive 32-bit longs from the source pointed to by a0 and writes each as two separate 16-bit big-endian words into eight-byte-strided slots at the destination in a1.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf

- `jump_to_decode_joystick_direction_to_v`: Jump stub: passes control straight on to decode_joystick_direction_to_value.
- `decode_joystick_direction_to_value`: Reads the JOY1DAT hardware register, masks bits for two directional axes, and maps the resulting combination to a numeric value stored at offset minus 2 from the frame pointer using a chain of conditional branches.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf

- `copy_sixteen_words_to_stack`: Loops sixteen times, reading a 16-bit word from each successive pair in the source array pointed to by d0 and storing it into a local stack buffer.
- `decrement_nibbles_and_scan_table`: Iterates over 16 rows of 12 columns using a table at offset negative 46 from A5, extracting each 4-bit nibble (column index times 4 gives the bit shift), decrementing it by one if nonzero, and writing the modified nibble back into the same word.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf

- `copy_sixteen_rows_to_table`: Loops sixteen times: each iteration increments a 16-bit row counter at offset negative twelve from the frame pointer, zeroes a 16-bit column counter at offset negative fourteen, then copies sixteen 16-bit words from a local source array starting at offset negative forty-six into a global table at address thirty-seven thousand and four using the row and column counters to compute offsets.
- `clear_buffer_and_dispatch_irq`: Clears a 32-byte buffer on the stack to zero using a loop of sixteen word writes, then reads the interrupt request register and if bit 5 is set, acknowledges interrupts by writing back the lower nibble with bit 15 set, then clears that acknowledgment, and calls a routine through a global function pointer.
- `decode_nibbles_and_call_handler`: Iterates over 16 words of a source table at offset negative 48 from the stack frame, extracting four-bit nibbles in steps of four across 12 iterations per word, incrementing each nibble by one if it is less than the corresponding nibble from a second table pointed to by a pointer at offset positive 8, and writing the modified nibble back into the source word.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf

- `parse_format_string_specifiers`: Parses a format string pointed to by a3, checking for characters '0', '*', and '.' to extract width and precision values from the argument pointer at offset -4 of the frame in a5.

### logged disk load from Fallen Angel (1989)(Emerald Software)[cr VF].adf

- `lookup_table_entry_by_index`: Reads a byte from memory indexed by a2 plus d7.w, subtracts 32, sign-extends and scales by 4, then loads a pointer from a table at global address 9812.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_function_with_aligned_size`: Sets up a stack frame, reads a value from offset 12 of the frame, adds 15, shifts right by 3 and masks to clear bit 0, then passes that as d0 along with the value at offset 16 in d1 to an indirect call through address a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_trap_with_args`: Pushes a pointer from a0 onto the stack, loads that pointer into a0, reads a longword from offset 8 into d0 and a pointer from offset 4 into a0, saves registers d1 through d7 and a1 through a6, sets d1 to 1, executes trap 0, then restores all saved registers and returns.
- `execute_trap_with_param`: Reads a longword from offset 4 of the stack into d0, saves registers d1 through d7 and a1 through a6, sets d1 to 2, executes trap 0, then restores all saved registers and returns.
- `multiply_and_trap`: Loads a pointer into a0, performs an unsigned 16-bit by 32-bit multiplication using a local variable, and calls a trap with d1 set to 7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `iterate_and_call_bitmask_entries`: Takes a pointer in offset 8 of the frame, reads a word from it shifted left by 3 as a size parameter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_linked_list_entries`: Loops over an array of pointers indexed by a counter up to a limit at offset 14 of the frame.
- `forward_nine_args_to_two_calls`: Sets up a stack frame, pushes nine longwords from offsets 8 through 40 of the frame onto the stack along with a pointer to global address 39446, then calls a routine at a fixed address.
- `allocate_and_call_with_string`: Sets up a stack frame, pushes the constant 2 onto the stack and calls an allocation routine at offset 20750, stores the returned pointer into a local variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `collect_values_into_local_buffer`: Calls several routines with various addresses and globals, then loops up to 11 times storing results from a routine call into a local buffer indexed by the counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `traverse_linked_list_call_function`: Loops while a global variable is nonzero: if the value at offset 8 of the node pointed to by a2 is greater than or equal to that global, it calls the function pointer stored at offset 12 of the node passing the node itself as argument.
- `update_global_offset_and_call`: Reads a longword from offset 8 of the caller's frame, subtracts it from a global variable at absolute address 40492, adds the result to another global word at 30530, then calls a subroutine.
- `call_function_and_compare_result`: Calls a function through a pointer stored at an absolute address, stores the returned word into a global variable, then compares that value against decimal 25.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_sprite_data_block`: Reads a sprite data block from a pointer loaded through the stack frame, extracts a word count and row size, then loops over rows calling another routine to process each row using a lookup table at global address 30532.
- `swap_bytes_via_lookup_table`: Performs a nested loop that swaps pairs of bytes between two buffers using a byte-lookup table indexed by register a2.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `configure_blitter_for_four_transfers`: Reads a parameter structure from the stack, computes a blitter size word by combining width and height fields, then sets BLTCON0, BLTCON1, BLTDMOD, and BLTDPTH registers.
- `blit_bitmap_pair_copper`: Computes horizontal clipping offsets between two source bitmaps based on their widths and relative positions, then programs the Amiga Agnus blitter with modulo, first/last-word masks, and control registers for a multi-pass copper-synchronized display operation.
- `frag_move_btst_beq_ori_moveq_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was zero, then merges 0 into d0 (5 times in a row), then loads 255 into d0, then returns.
- `free_doubly_linked_list_nodes`: Walks a doubly linked list starting from the pointer at offset 0 of the first argument, recursively freeing each node's data via one callee, unlinking each node from the list using the second argument as a helper, and sets the head pointer to zero when the list is exhausted.
- `free_linked_list_nodes`: Walks a linked list starting from a pointer at offset 12 of the frame in a5, calling a deallocation routine on each node's data.
- `remove_all_nodes_from_list`: Reads a node pointer from offset 8 of the frame, then loops while that node is not null and its next pointer differs from itself.
- `get_first_list_node_or_null`: Loads a pointer from offset 8 of the frame into a1, compares it with the address stored at offset 8 itself.
- `insert_node_into_doubly_linked_list`: Inserts a new node (at offset 8 of the frame) into a doubly linked list by splicing its pointers through the next pointer at offset 4 and the previous pointer at offset 0 of adjacent nodes, then compares the head pointer to verify consistency before returning.
- `unlink_node_from_doubly_linked_list`: Removes a node from a doubly linked list by patching the next pointer at offset 4 of the previous node and the previous pointer at offset 0 of the following node to bypass the target, then calls another routine with the same node pointer as argument.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at a0, then removes the stack frame held in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_blitter_interrupt_request`: Reads the INTREQR register and checks bit 5; if set, it acknowledges bits 4 through 6 of the interrupt request by writing to INTREQ, then calls a handler routine via two global function pointers before returning with rte.
- `frag_movem_move_and_lea_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to d0, then masks d1 with d0, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `configure_sprite_position_registers`: Increments a global counter at 40492, calls two subroutines (one of which checks bit 0 of a global byte at 30894), then writes the address of a global table at 30900 into seven consecutive sprite horizontal position registers starting at hardware address a fixed address using a loop with dbra.
- `clear_flag_and_copy_blitter_data`: Clears bit 0 of a global byte at an address stored in memory, loads a long word from a global pointer, and stores the upper and lower 16-bit halves as separate words into a fixed buffer starting at offset 106 of a table in chip RAM.
- `frag_btst_beq_bsr_moveq_rts`: Short code fragment that tests bit 7 of d1, then branches if the last result was zero, then calls another routine, then loads 0 into d0, then returns.
- `toggle_global_flag_and_reset_fields`: Writes a 16-bit value to offset 156 of the structure in a0, then checks a global byte variable; if it is not one, sets it to one and returns.
- `traverse_list_and_invoke_callbacks`: Walks a linked list starting from a global head pointer, incrementing a global counter each call; for each node whose priority field at offset 8 is less than or equal to the counter, it calls the function pointer stored at offset 12 of that node, passing the node as argument.
- `set_cop1_and_wait_loop`: Loads a pointer from a global variable, dereferences it with an offset of 8 to compute a new value stored back into the global, writes that value to the COP1JMP low byte register, then ORs the global with 1 and enters a busy-wait loop decrementing a counter until it reaches zero.
- `copy_rows_to_display_buffer`: Loops 16 times over rows; for each row it waits until a hardware register at offset 56814 reaches value 384, then copies 16 words from a source buffer in the stack frame into a display buffer starting at address 56814 using a row counter and column index.
- `start_audio_channel_via_dma`: Looks up an audio descriptor from a table indexed by a parameter, sets global state bytes, masks and restores INTENA and INTREQ, writes the descriptor fields to AUD0LCH, AUD0LEN, AUD0PER, and AUD0VOL registers, then enables DMA with bit 15 set in DMACON.
- `wait_until_global_counter_reaches_target`: Reads a signed byte parameter from the stack frame, adds it to a global counter value, and enters a loop that repeatedly compares the global counter against the computed target, branching back until the counter is no longer less than the target.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_cia_a_data_register`: Reads a byte from a CIA data register into a local variable, sign-extends and tests the parameter; depending on its value it either returns zero or sets the result to 176 (decimal), then masks off the lower byte before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_entity_event_frame`: Reads a type field at offset 34 of a sub-structure within the frame pointed to by a5, dispatches an event based on that type and another value at offset 32, then iterates a linked list starting from a global pointer checking each node's byte at offset 43 against values 8, 10, 20, 21, and 22 to call corresponding handlers.
- `dispatch_event_by_type_byte`: Loads a pointer from offset 12 of the frame in a5, reads a type byte from offset 11 of the frame, indexes into a lookup table at 32424 to get a dispatch code in d4, then compares that code against constants 1 and 9 along with a word at offset 32 of the structure to select a handler path.
- `store_handler_address_in_structure`: Compares a byte in d4 against a global variable at 40508; if they match it branches forward, otherwise it loads the address of a table at 32566 into a0 and stores that address at offset 28 of the structure pointed to by a2, then branches to a shared exit.
- `dispatch_via_jump_table`: Compares a byte in d4 against constants 9 and 2, then checks a global variable for equality; if neither matches it loads an address from a fixed location into offset 28 of the structure in a2, otherwise it uses d4 as an index below 13 to look up a word in a jump table and branches to the selected handler.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_link_movem_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then tests the memory at an offset from a5, then branches if the last result was not zero, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `iterate_and_free_linked_nodes`: Loops over 11 entries indexed by a counter from 0 to 10, calling a deallocation routine twice per entry with size 14 on two separate global tables, then walks a linked list through a third table; for each node whose byte at offset 23 has bit 1 set it calls another routine with the value at offset 8 of that node before advancing to the next pointer.
- `process_linked_list_entries_by_type`: Iterates over five linked lists indexed 4 through 8 from a pointer table, walking each list via next pointers; for indices 6 and 7 it checks bit 7 at offset 21 of a sub-structure and dispatches to one of two called routines based on a type word at offset 16, and for other entries calls a third routine with coordinates from offsets 18 and 20 plus a pointer from a global table.
- `iterates_linked_list_entries`: Loops over a range of pointer-sized elements indexed by a start and count parameter, dereferencing each as a node in a linked structure.
- `conditionally_frees_and_deallocates`: Tests a parameter at offset 8; if zero it returns immediately.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `updates_entity_scroll_position`: Reads a structure pointer from its argument at offset 16 into a3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_entity_and_sub_entity`: Reads an entity pointer from offset 8 of the stack frame into a2, then reads a sub-pointer from offset 16 of that entity into a3; it calls another routine with the sub-pointer, then calls a library routine at a fixed address with the entity pointer.
- `updates_entity_scroll_without_call`: Reads an entity pointer from its argument.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_entity_and_child_node`: Reads an entity pointer from offset 8 of the stack frame into a2, loads a child pointer from offset 16 of that entity into a3, calls another routine on the child, then dispatches through a library call at a fixed address passing the entity.
- `adjust_entity_offset_by_scroll`: Reads an entity pointer from the stack argument.
- `frag_movea_unlk_rts_cmpi_bne`: Short code fragment that copies the top of the stack to a2, then removes the stack frame held in a5, then returns, then compares the memory at an offset from a2 with 61, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `resets_entity_to_default_state`: Checks whether the state word at offset 32 of the structure in a2 equals 1; if so it sets the field at offset 38 to 140 and offset 36 to -50.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `invoke_two_methods_on_object`: Loads an object pointer from offset 8 of the stack frame into a2, pushes the longword at offset 16 of that object onto the stack and calls a subroutine via bsr, then pushes the object pointer again and calls another routine via jsr to an absolute address, restoring the stack between calls.
- `dispatch_object_type_handler`: Reads a type word at offset 32 of the structure pointed to by the caller's frame pointer and branches on it: returns immediately for types 23 or 34, otherwise loads a byte from offset 43 into d0 as a sub-type selector.
- `clamp_position_and_sync_scroll`: Clamps a signed word at offset 36 of the structure in a2 to the range from -40 to 360 by clearing or setting a flag word at offset 34.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compares_entity_proximity_values`: Takes two pointers as parameters.
- `resolve_entity_collision_response`: Reads the type word at offset 32 of the second entity structure; if it equals eighteen, twenty-one, or thirty-four, returns zero immediately.
- `handle_entity_collision_response`: Stores a fixed address into offset 28 of the structure in a3, then uses a jump table on a value below 5 to dispatch; it compares word fields at offsets 34 and 36 between two entities in a2 and a3, checks d4 against constants 1 and 2, and conditionally calls another routine with pairs of entity pointers and a flag pushed on the stack.
- `frag_link_movem_movea_move_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then copies the memory at an offset from a5 to a3, then copies the memory at an offset from a5 to d4, then copies the memory at an offset from a3 to d5, then loads 0 into d0, then copies the memory at an offset from a3 to d0, then jumps to another point in the code.
- `resets_entity_state_conditionally`: Checks whether a register value equals 22; if not, it stores pointers to a data table at offsets 24 and 28 of the structure in a3, clears the byte at offset 42, and sets the state word at offset 32 to 22.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrements_counter_and_restores_registers`: Decrements a long value in d0 by 1 and branches to an earlier address if the result is zero, forming a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_counter_and_switch_state`: Reads an entity pointer from its argument and decrements a byte counter at offset 44 by a parameter value.
- `test_rectangle_overlap_flags`: Computes four coordinate differences from two structures and tests them against boundary constants (4, 10, 16) to detect spatial overlap.
- `decrement_counter_and_emit_sprites`: Decrements a global word counter, calls another routine with the new value and a return address, then loops three times reading bytes from a local buffer, subtracting 29 to index into a pointer table at a global address, and calling another routine with each resolved pointer along with an offset derived from the loop index.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_joystick_and_set_position`: Calls several subroutines, then polls the CIAA_PRA register in a loop until both fire-button bits (mask 192) are no longer set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_string_to_table_entries`: Loops param_4 times, each iteration reading a signed byte from a source buffer at param_3, subtracting 32 and multiplying by 4 to index into a global pointer table, saving the byte at offset 19 of the pointed entry, overwriting it with param_5, calling another routine with computed offsets into param_1 and param_2 scaled by the loop counter times 9, then restoring the saved byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_direction_based_position_offset`: Reads a direction byte from its parameter, masks the lower three bits and doubles the result to index into a word table at a global address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `start_amiga_audio_channel_2`: Initializes an audio channel structure with defaults, reads a command byte from a table; if the byte is 128 or higher it writes to DMACON and AUD0LCH, clears and increments a global counter in a loop up to 50, then fetches the next command byte and calls itself recursively.
- `init_audio_channel_defaults_a`: Stores a longword from a global variable at offset 20 of the channel structure pointed to by the frame-local pointer, writes volume 50 at offset 30, stores the address of a frequency table at offset 26, reads a word from a hardware register at offset 8370, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `init_audio_channel_defaults_b`: Stores a longword from a global variable at offset 20 of the channel structure, writes volume 25 at offset 30, stores the address of a frequency table at offset 26, reads a word from a hardware register at offset 8370, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `init_audio_channel_defaults_c`: Stores a longword from a global variable at offset 20 of the channel structure, writes volume 60 at offset 30, stores the address of a different frequency table at offset 26, reads a word from a hardware register at offset 8372, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `init_audio_channel_defaults_d`: Stores a longword from a global variable at offset 20 of the channel structure, writes volume 25 at offset 30, stores the address of a frequency table at offset 26, reads a word from a hardware register at offset 8372, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `init_audio_channel_defaults_e`: Stores a longword from a global variable at offset 20 of the channel structure, writes volume 40 at offset 30, stores the address of a frequency table at offset 26, reads a word from a hardware register at offset 8374, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `init_audio_channel_defaults_f`: Stores a longword from a global variable at offset 20 of the channel structure, writes volume 42 at offset 30, stores the address of a frequency table at offset 26, reads a word from a hardware register at offset 8376, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `init_audio_channel_defaults_g`: Stores a longword from a global variable at offset 20 of the channel structure, writes volume 15 at offset 30, stores the address of a frequency table at offset 26, reads a word from a hardware register at offset 8376, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `init_audio_channel_defaults_h`: Stores a longword from a global variable at offset 20 of the channel structure, writes volume 45 at offset 30, stores the address of a frequency table at offset 26, reads a word from a hardware register at offset 8378, shifts it right by one, and stores the result as the period at offset 24, then branches into shared continuation code.
- `start_amiga_audio_channel`: Initializes an audio channel structure with defaults from globals, then reads a command byte from a table in d4; if the byte is 128 or higher it writes only DMACON to start the channel, otherwise it also programs AUD0LCH, AUD0LEN, AUD0VOL and AUD0PER registers for the indexed channel before starting DMA via DMACON with bit 15 set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_waypoint_and_update_sprite`: Advances through an array of 8-byte waypoint entries indexed by a counter, accumulating horizontal and vertical offsets (direction depends on a flag bit in the parent structure), stores a byte from each entry, increments the index, and when the terminator value is reached resets to a previous pointer and sets a default offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_structure_and_dispatch`: Loads a pointer from offset 8 of the frame, reads a sub-pointer at offset 16 of that structure and passes it to another routine via bsr.
- `init_structure_with_default_values`: If a global variable does not equal 7, stores the value 34926 at offsets 28 and 24 of the structure passed in a0, stores 34 at offset 32 as a word, clears the byte at offset 42 to zero, then returns; otherwise it falls through into adjacent data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_sprite_collision_pairs`: Reads a type field at offset 32 of the second argument structure and returns immediately if it matches one of five specific values (29, 32, 38, 39, or 47).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scroll_screen_frame_by_frame`: Loops while a 16-bit vertical position at offset -2 of the frame pointer in a5 is less than 864, calling a wait routine each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_dialogue_text_sequence`: Computes a text offset by subtracting a global value from a table entry, then loops thirty times rendering three lines of text via a blitter routine using word-mode parameters.
- `format_string_and_null_terminate`: Stores the first argument pointer into a global variable, then calls a formatting routine with that pointer as the format string and the second argument as data, using a callback.
- `store_byte_and_advance_pointer`: Stores the low byte of a local variable into the buffer pointed to by a global pointer, then increments that global pointer by one.
- `write_bytes_from_table_loop`: If the fourth parameter equals 4, loads a 16-bit value from the address in the first parameter into a register.
- `copy_bytes_from_table_loop`: Loops by calling a function that returns an address, decrements a pointer in a2, stores the byte at offset 150 of the returned address to the address in a2, then calls another function; after the loop it checks whether a field at offset 20 of the frame is zero and returns either null or the final pointer value combined with 10.
- `format_output_specifier`: Parses a printf-style format specifier starting at a percent sign, handling flags for left-align (minus), zero-pad (zero), width digits, and precision after a dot, then formats the next argument as a signed decimal integer or a null-terminated string.
- `parse_command_line_token`: Reads characters from an input string pointed to by a3, dispatching on token values: for one token it reads a numeric argument via a recursive call and adjusts a pointer; for another it computes the length of a null-terminated string stored at a pointer; then it feeds individual characters through a callback function in a2 up to a maximum count, advancing the input pointer and accumulating a character count.
- `parse_formatted_output_specifier`: Parses printf-style format specifiers starting at percent, handling flags (minus for left-align, zero-pad, space), a default width of 32 and maximum width of 10000, decimal precision digits read via a character-type lookup table, and delegates numeric argument extraction to a recursive command-line token parser.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_packed_sixteen_bit_pair`: Takes a 32-bit value in d0 split into two 16-bit halves and divides both by a 16-bit divisor in the upper half of d1.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.

### Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 576000-576112 beside a logged load (code never loaded by a reference run, load address unknown)

- `frag_ori_movea_jsr_movem_rte`: Short code fragment that merges 214 into d0, then copies a fixed memory address to a1, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns from the exception.

### Fallen Angel (1989)(Emerald Software)[cr VF].adf bytes 615424-615600 beside a logged load (code never loaded by a reference run, load address unknown)

- `format_signed_integer_as_string`: Negates a value at offset 12 of the frame if it is negative and sets a sign flag at offset 20, then converts the absolute value to decimal digits by calling two helper routines in a loop.
