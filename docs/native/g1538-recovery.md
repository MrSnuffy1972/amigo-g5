# Game 1538 (ghouls 'n ghosts (1989)(u. s. gold)[cr][t]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01538). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 83 raw-word lines |
| Functions named and described | pass, 76 of 76 named (0 author symbols), 76 of 76 described (16 by rule, 42 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 66 of 66 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2203 of 2203 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 8984 |
| data | 749685 |
| padding | 627 |
| unused | 141824 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr][t].adf:GhoulsNGhosts | 2 | 2193 | 75 |
| Ghouls 'N Ghosts (1989)(U. S. Gold)[cr][t].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr][t].adf:GhoulsNGhosts

- `handle_workbench_startup_message`: Program entry point that finds the current task and, when its command-line field is zero, waits on its message port and takes the startup message.
- `open_libraries_and_run_steps`: It opens two shared libraries via an exec open call, storing a pointer from one of them, then hands control to a routine that prints text and runs nine unnamed steps in sequence.
- `open_libraries_with_error_cleanup`: Opens two shared libraries through the exec open call and stores a pointer obtained from one of them.
- `close_window_and_libraries`: Cleanup routine that closes the window and then closes the two libraries, each only when its stored handle is nonzero.
- `print_text_then_run_steps`: Calls the intuition text printing function through a stored library base, then runs nine unnamed routines in sequence and makes one final library call.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.
- `call_two_library_functions`: Calls two library functions one after the other through a base held in a register, at offsets the listing does not name.
- `dispatch_port_message_codes`: Message-loop handler stored in data that waits on a message port and takes messages until one arrives, then branches on a code field of the message.
- `poll_structures_and_dispatch`: It repeatedly calls two routines through offsets in a global structure until the second one returns a nonzero result.
- `dispatch_port_message_codes_2`: Message-loop handler that waits on a message port, takes messages until one arrives, then branches on a code field of the message.
- `print_intuition_text_item`: Calls the intuition text printing function through a stored library base and returns.
- `reply_to_exec_message`: Calls the exec reply-message function through a stored library base and returns.
- `setup_sprite_copper_display`: Pseudo-code could not be produced, so this rests on the listed facts only: it calls the supervisor-state function, writes the sprite pointer, copper list and display control registers, and refers to the text ARTHUR1.SPR. One routine calls it.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.
- `resolve_compressed_data_entry`: Loads a destination address and a compressed-block pointer from a table, then compares bytes sequentially against data at a global pointer until a mismatch or null terminator.
- `decode_arithmetic_coded_block`: Reads a destination offset from the compressed stream relative to a base pointer, reads a 32-bit value and a bit-count of 3, then calls a bit-decoding routine.
- `shift_bits_and_store_byte`: Runs an outer loop controlled by a counter in d2 and an inner loop of 8 iterations controlled by d1.
- `decompress_arithmetic_coded_data`: Decodes arithmetic-coded data by reading bits from a 32-bit word via a pointer in A0, shifting them into an accumulator register D3, and storing each completed byte to a buffer pointed to by A2.
- `frag_moveq_bsr_addq_move_bra`: Short code fragment that loads 2 into d1, then calls another routine, then adds 7 to d2, then copies d2 to d3, then jumps to another point in the code.
- `frag_moveq_bsr_move_bra`: Short code fragment that loads 8 into d1, then calls another routine, then copies d2 to d3, then jumps to another point in the code.
- `frag_moveq_lsr_bne_bsr_bcs_bra`: Short code fragment that loads 8 into d1, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 14 into d1, then jumps to another point in the code.
- `decompresses_run_length_encoded_data`: Decodes RLE-compressed data by reading a bitstream from a 32-bit word via a pointer in A0, using helper routines to refill the bit buffer when exhausted.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `frag_subq_clr_lsr_beq_roxl_dbra_rts`: Short code fragment that subtracts 1 from d1, then clears d2, then shifts d0 right by 1, then branches if the last result was zero, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `execute_loop_with_table_dispatch`: Reads a global index masked to 4 bits, multiplies it by 20 for an offset and by 320 for a data pointer, then loops a counter from a global variable down to zero.
- `lookup_byte_from_nested_table`: Masks d0 and d1 to 16 bits, extracts bit 4 of d0 as a selector, shifts d1 right by 4 and multiplies by 176 to compute an offset into a data area at a fixed base address.
- `compute_masked_coordinate_difference`: Reads two 16-bit values from the structure pointed to by a0, subtracts from each a corresponding global word (at offsets a fixed address and a fixed address), then calls another routine with the differences in d1 and d2 to compute an address.
- `calculate_and_store_address`: Tests d1 for sign; if negative it clears then shifts right by 3 to produce an address.
- `test_four_way_overlap_condition`: Reads a byte from offset 20 of the structure in a1, shifts it left by 3 to form an index, and performs four signed 16-bit addition-and-subtraction comparisons between coordinate pairs at offsets 0 and 2 of structures pointed to by a0, a1, and an indexed entry from a table via a2.
- `frag_movem_clr_move_asl_lea_swap_rts`: Short code fragment that saves registers on the stack, then clears d1, then copies the memory at an offset from a0 to d1, then shifts d1 left by 3, then loads the address of a fixed memory address into a1, then copies d0 to an indexed entry from a1, then swaps the halves of d0, then copies d0 to an indexed entry from a1, then restores saved registers from the stack, then returns.
- `decode_joystick_and_handle_interrupt`: Reads two 16-bit words from the pointer in a0, computes parity via shift-and-XOR for each, and sets bits 0 through 3 in the byte at a1 accordingly, also testing bit 9 of the first word and bit 1 of the second.
- `build_object_from_template`: Calls another routine with two fixed addresses and zero, then loads a global pointer into a0 and copies two words from a template area at offset 35680 into it, stores the template address at offset 4 and the value 40 at byte offset 20.
- `bcd_adjust_and_compare`: Stores d0 into a global variable, sets the extend flag via CCR, then performs four successive abcd operations across two buffers to propagate BCD carries.
- `frag_movem_bsr_move_addi_lea_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to a fixed memory address, then adds 2 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `filter_and_copy_chars`: Loops 3 times copying characters from the source pointed to by a1 to a fixed destination buffer.
- `frag_adda_cmpi_bne_rts`: Short code fragment that adds 2 to a0, then compares the memory at a0 with an address, then branches if the last result was not zero, then adds 8 to a0, then returns.
- `decode_run_length_byte_stream`: Reads a byte stream from a0 into a destination buffer in a1 using run-length encoding: a control byte with its high bit clear is followed by that many literal bytes copied verbatim, while a control byte equal to 128 signals a negative (repeated) count whose absolute value of the next byte determines how many times the following byte is written.
- `compute_indexed_structure_address`: Reads two 16-bit values from global variables at offsets a fixed address and a fixed address, shifts the second left by 3, subtracts 1, multiplies by 40, adds the result to the first value, then adds that combined offset to a base address at a fixed address to produce a pointer in a1.
- `frag_cmpi_beq`: Short code fragment that compares the memory at an offset from a0 with 255, then branches if the last result was zero.
- `resolve_indexed_entry_from_table`: Tests a global flag byte and d0; if both are zero it sets d0 to 160, otherwise it sets the flag to 1, reads a byte from a table at a fixed address indexed by d0, subtracts 48 (ASCII zero), masks to a byte, shifts left by 4, and adds the result to a base address at a fixed address, returning the pointer in a3.
- `copy_bytes_into_strided_buffer`: Saves registers a1-a2 on the stack, then loops 7 times copying two bytes from the source in a3 to offsets 0 and 2240 of the destination in a1 while clearing bytes at offsets 4480 and 6720, advancing a1 by 40 each iteration.
- `update_display_scroll_position`: Waits until the vertical beam position register reads decimal 200, then copies a global word value into seven consecutive pairs of words in a table at offsets 2 through 38, incrementing the source by decimal 8400 between each pair.
- `align_and_copy_bitplane_rows`: Tests the low nibbles of three successive words at a0 against masks 15, 240, and 3840, decrementing the pointer for each nonzero nibble field.
- `compare_nibbles_and_configure_blitter`: Contains multiple code paths: the first compares masked nibble fields of two words at a0 and a1, incrementing a1 by 1, 16, or 256 on mismatch and setting d0 to 1.
- `initialize_display_layer_state`: Checks a global flag, enables interrupts via INTENA, clears a 256-byte buffer starting at a table address, then reads a level index from a global word and copies sprite pointer data from two tables into working state.
- `update_sprite_pointer_and_word`: Tests a flag byte at offset -8 from a6+d6 and exits if zero.
- `copy_sprite_data_and_set_dmacon`: Loads a pointer from offset 48 of the structure indexed by d4 in a6, adds 32 to it, stores that pointer into the address at offset 32 of the structure indexed by d4 in a5, then copies a word from the adjusted pointer into the address at offset 16 of the same a5-indexed structure.
- `frag_movea_move_rts`: Short code fragment that copies an indexed entry from a5 to a1, then copies d0 to the memory at a1, then returns.
- `clamp_value_against_global_limit`: Masks d0 to a byte, reads a global byte at a fixed address into d3, shifts it right by 2, and clamps d0 down to that shifted value if d0 exceeds it.
- `update_sprite_state_machine`: Processes sprite animation state by reading a sign flag at offset -16 from the indexed structure in a6 and branching on it.
- `frag_move_bsr_jsr_nop_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then calls another routine (2 times in a row), then pauses for one no-operation step (4 times in a row), then returns.
- `run_initialization_sequence_loop`: Stores 3 into a global counter at 29b58, clears another global at 29b5a, then calls six subroutines in sequence.
- `copy_data_block_to_buffer`: Reads a word from a table at address 2b0b2 and compares it against -1; if not equal, it calls a status update routine with value 1, checks a global flag, then loops to copy bytes from offset 24 of the structure at 4dee0 into a destination buffer pointed to by a global pointer.
- `checksum_longword_table_at_address`: Loads a base address at a fixed address into a3, saves the longword at offset 20 as a reference value, clears that offset, then loops 127 times subtracting successive longwords from d0 while advancing a3.
- `walk_linked_list_and_copy_words`: Loads a base address at a fixed address into a0 and a destination at a fixed address into a1, reads a global longword at a fixed address as an index, then calls another routine to update a global status.
- `search_table_by_byte_comparison`: Loads a base address at a fixed address into a0, clears a global longword at a fixed address, then reads a pointer from the global at a fixed address into a1.
- `initialize_entity_from_source_data`: Checks a global flag to avoid re-entry, reads a word from a source table and calls another routine with it as a parameter.
- `copy_entries_to_linked_list`: Checks a global flag then reads a count from offset 12 of a source structure at a fixed address.
- `copy_block_and_call_status_routine`: Checks a global flag, then calls another routine with parameters loaded from two fixed-address structures.
- `update_global_status_conditional`: Saves all registers on the stack, then stores a status value returned by a helper into a global variable at offset 29e06.
- `calculate_modulo_and_range`: Performs division and modulo operations on an input value and adjusts the result based on a comparison.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 16384 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 33792 to the memory at an offset from a1, then copies 17545 to the memory at an offset from a1, then copies 33296 to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then returns.
- `poll_disk_until_ready`: Compares two pairs of global words for equality to decide whether to proceed.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `scan_table_until_routine_succeeds`: Repeatedly finds the next record whose first word matches a counter, calls a routine with it and increments the counter, stopping when that routine returns one and then returning zero.
- `interleave_bit_patterns`: Iterates through two memory buffers to create an interleaved bit pattern in a destination buffer.
- `pack_bit_interleave_table_entries`: Calls a helper, then for ten table entries interleaves the bits of two longword fields and writes the high and low bytes of the low sixteen bits into a per-entry table, advancing by sixteen bytes each time.
- `locate_sync_words_in_buffer`: Scans a data buffer for a fixed sync word and records up to ten positions in a table, backing up one word when the match is not exact; it stops at the end of the buffer.
- `iterate_counter_toward_target_limit`: Reads two 16-bit global values as a current counter and a target; if the target exceeds 80 it exits early, otherwise it loops decrementing the counter by one and calling two subroutines each iteration until the counter reaches or passes the target.
- `poll_fire_button_with_delay_loop`: Compares two global word values and exits if equal.
- `frag_subi_bne_rts`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_move_bclr_ori_addi_rts`: Short code fragment that copies a fixed memory address to d7, then clears bit 0 of d7, then clears bit 2 of d7, then copies d7 to a fixed memory address, then merges 125 into d0, then copies a fixed memory address to d3, then adds 3 to d3, then clears bit d3 of d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_addi_bclr_tst_beq_bra`: Short code fragment that copies 127 to d1, then copies a fixed memory address to d0, then adds 3 to d0, then clears bit d0 of d1, then tests a fixed memory address, then branches if the last result was zero, then clears bit 2 of d1, then jumps to another point in the code.
- `pulse_cia_port_with_delay`: Writes value 125 then 127 to the CIAA_PRA register with a conditional bit clear based on a global word.
- `toggle_ciab_data_register`: Writes four successive byte values (255, 231, 255, 239) to the CIAB_PRB data direction register at a fixed address, separated by nop delays between each write, then returns.

### Ghouls 'N Ghosts (1989)(U. S. Gold)[cr][t].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
