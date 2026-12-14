# Game 6392 (pinball magic (1989)(loriciel)[cr pna]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06392). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (916896 top-level bytes in 54 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 26 of 26 units identical (bytes and relocations), 26 raw-word lines |
| Functions named and described | pass, 623 of 623 named (0 author symbols), 623 of 623 described (331 by rule, 248 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3334 of 3334 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10225 of 10226 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 461358 |
| code | 41798 |
| data | 253730 |
| padding | 11530 |
| unused | 148480 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| RUN | 2 | 575 | 16 |
| NOFASTMEM | 9 | 319 | 18 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:RES | 1 | 10 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:INGAME | 1 | 383 | 23 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:LED | 1 | 227 | 9 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:PINBALLMAGIC3.0 | 2 | 498 | 18 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF1 | 1 | 3 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF10 | 1 | 0 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF2 | 1 | 1 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:FLIP | 1 | 5657 | 401 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF3 | 1 | 0 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF11 | 1 | 0 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF12 | 1 | 0 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF4 | 1 | 1 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF5 | 1 | 0 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF6 | 1 | 0 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF7 | 1 | 0 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:money | 2 | 106 | 4 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF9 | 1 | 3 | 1 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:PM-SCOREFINAL | 2 | 498 | 34 |
| Pinball Magic (1989)(Loriciel)[cr PNA].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 258 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1656 | 77 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: file FLIP5 (header 37654 bytes, blocks hold 6800): its blocks are judged as raw blocks outside the filesystem
- 9 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 244 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 2-7 (bytes 1024-4096) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.60)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 11-21 (bytes 5632-11264) outside the filesystem hold data, not code (opcode density 0.016, entropy 6.68)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 30-32 (bytes 15360-16896) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.77)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 971-978 (bytes 497152-501248) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.22)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 1642-1646 (bytes 840704-843264) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.39)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 1683-1683 (bytes 861696-862208) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.84)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 1694-1726 (bytes 867328-884224) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.47)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 1734-1737 (bytes 887808-889856) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.13)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 1745-1745 (bytes 893440-893952) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.47)
- pinball magic (1989)(loriciel)[cr pna]/Pinball Magic (1989)(Loriciel)[cr PNA].adf: blocks 1749-1751 (bytes 895488-897024) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.80)
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### RUN

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_object_from_template`: Sets a bit in a bitmask at the address in a1 using the bit index in d0, then initializes an object structure by populating multiple fields from template tables indexed by type and ID values.
- `allocate_text_entry_and_copy`: Reads a type byte from a table indexed by the object's ID, stores it at offset 20 and computes an entry size stored at offset 24, then calls two dispatcher routines to allocate memory.
- `copy_table_entry_bytes`: Computes an entry size as the value at offset 12 of the descriptor in a1 plus 11, stores it at offset 16, and sets a counter from the value at offset 20 minus 1.
- `initialize_pinball_table_entry`: Initializes a table entry by setting its type to 10, copying coordinates from a source index, and clearing specific fields.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `initialize_object_and_display_lists_2`: Stores the value at offset 60 of the object in a1 into offset 104, then sets up parameters (a pointer from offset 52, constant 800, and the value at offset 32) with command 88 and calls through a5.
- `initialize_object_and_display_lists`: Computes a combined index from two fields of the object in a1, stores the object's field at offset 28 into a display list entry, then calls a dispatcher routine twice with command 88 to register and unregister display entries.
- `reset_object_and_clear_display_lists`: Calls a dispatcher routine repeatedly with command 148, then command 136, stores zero at offset 124 of the object in a1 and copies its first field to offset 128.
- `allocate_and_initialize_element`: Allocates memory for two fields within a structure pointed to by a1 using a dispatcher routine, then initializes these fields with pointers derived from a global table.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `frag_clr_moveq_add_lsr_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 4 into d2, then adds a1 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `rebuild_doubly_linked_list`: Loops over a chain of nodes pointed to by a1, calling an allocator routine (via a5) with size 24 to create new nodes and size 28 for successor data, then links each new node into a doubly-linked list stored in the table at a0 using indices scaled by four.

### NOFASTMEM

- `parse_cli_command_line`: Parses the command line by stripping trailing whitespace and splitting arguments on spaces or tabs, handling quoted strings with escape sequences for newline and escape characters.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `wait_for_alloc_vector_release`: Hooks the memory allocation vectors and repeatedly delays while checking whether they are still in use.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_set_function`: Library stub: loads its arguments and the exec library base, calls SetFunction and returns its result to the caller.
- `frag_bset_movea_jmp`: Short code fragment that sets bit 1 of d1, then copies a fixed memory address to a0, then jumps to the address in a0.
- `frag_bset_movea_jmp_2`: Short code fragment that sets bit 1 of d1, then copies a fixed memory address to a0, then jumps to the address in a0.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:RES

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:INGAME

- `initialize_and_close_libraries`: Saves registers d1-d7 and a0-a6 on the supervisor stack, calls four initialization subroutines in sequence (opening libraries, setting up display, initializing game state), then loads a library handle from a global variable into a1, retrieves the exec base from absolute address 4, calls CloseLibrary through it, restores all registers, and returns zero.
- `open_libraries_and_allocate_memory`: Opens dos.library and graphics.library via exec.OldOpenLibrary, storing handles in globals; if either fails it branches to an error path.
- `frag_move_bsr_bra`: Short code fragment that copies the top of the stack to d0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_movea_adda_move`: Short code fragment that calls another routine, then copies a fixed memory address to a0, then adds 64 to a0, then copies an address to the memory at a0, then calls another routine.
- `frag_movea_move_jsr`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a1, then copies an address to d0, then calls another routine.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `initialize_display_and_coppper_list`: Copies chip memory addresses from a table into four bitplane descriptor entries spaced 40 bytes apart, adding offsets of 10240 to each address.
- `frag_btst_bne_beq_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then returns.
- `open_read_and_close_file`: Calls the DOS Open routine with a filename pointer in d1 and access mode 1005 (read).
- `decode_run_length_bitmap_data`: Parses a BODY-tagged chunk of compressed bitmap data from a source buffer pointed to by a1.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 15 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `initialize_game_and_wait_for_button`: Stores a pointer derived from a global base plus offset 186 into a global variable, calls several initialization subroutines (including one that opens and reads a file), clears counters in d3 and d7, loads a value of a fixed address at offset 64 from the global base, then polls bit 6 of CIAA_PRA at a fixed address in a loop until the fire button is released before calling two final subroutines.
- `scale_colors_to_palette_registers`: Reads a count from offset 44 of the structure in a1, divides it by 3 minus 1 to get the number of color entries.
- `frag_move_dbra_rts`: Short code fragment that copies 12288 to d6, then loops back while counting down d6, then returns.
- `update_scroll_and_refresh_display`: Decrements a global frame counter by a speed value and, when it underflows, resets the counter to four thousand and advances through a table of scroll offsets; once all entries are consumed the direction is reversed.
- `frag_move_subq_bpl_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not negative, then returns.
- `scroll_word_pair_display_buffer`: Advances a global pointer by 16 bytes; if it reaches or exceeds a limit (base plus 2948), resets it to base plus 186 and copies seven pairs of words from a template table into the buffer area starting at base plus 74.
- `scroll_display_buffer_backward`: Calls another routine three times to fill a source area, then shifts four words backward within a destination buffer and copies one more word from a source table; if the source pointer has not reached its end it writes five words into the COLOR17 hardware register.
- `scroll_display_buffer_forward`: Shifts four words forward within a destination buffer and copies one word from a source table; if the source pointer has not reached its end it writes five words into the COLOR17 hardware register and calls another routine four times.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `invoke_computed_address_routine`: Reads a global index value, multiplies it by 4 and adds 4 to compute an address.
- `frag_movem_movea_adda_jsr_move_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then adds 686 to a0, then calls the routine whose address is in a0, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:LED

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `write_nonempty_string_to_output`: When its nonzero argument is set, measures a null-terminated string and writes it through the DOS Write routine to the saved output handle, skipping empty strings.
- `terminate_string_at_length`: When a task field is set, saves the buffer pointer in a global slot and writes a null terminator at the position given by the length argument.
- `parse_next_argument_token`: Advances a global argument pointer past spaces, then extracts the next token, accepting quoted strings and stopping at a space or comma.
- `frag_movem_clr_move_movea_jsr_btst_rts`: Short code fragment that saves registers on the stack, then clears d0, then clears d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests bit 12 of d0, then restores saved registers from the stack, then returns.
- `wait_and_get_message`: If a stored field is zero, waits for a signal on a port, fetches a message from it through the library, and calls one unnamed routine when that message's field is nonzero.
- `reply_message_and_return`: Checks a global message pointer; if non-zero, calls Forbid then ReplyMsg with it before returning.
- `compare_strings_case_insensitive`: Compares two byte strings character by character, converting lowercase letters to uppercase before comparison, and advances both pointers until a mismatch or a zero terminator is found.
- `process_led_command_arguments`: Checks whether a global flag is zero; if so, parses the next argument token and compares it case-insensitively against three strings.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:PINBALLMAGIC3.0

- `wait_for_port_message`: Finds the current task, returns zero immediately if a field at a fixed offset in that task is non-zero, otherwise opens a library into a global variable, waits on the task's message port, stores the received message in a global variable, calls a routine through a function pointer read from the library base, then forbids multitasking and replies to the stored message.
- `open_graphics_iff_intuition_libraries`: Opens graphics.library and iff.library via OldOpenLibrary, storing their base pointers into consecutive global variables, then opens intuition.library with tag list version 14 via OpenLibrary.
- `initialize_audio_and_timers`: Stores a fixed value into a global variable, then calls another routine and adds its result together with a constant to fill fourteen consecutive longword slots in a global table with a running sum.
- `convert_word_to_hex_digits`: Takes the word in d0 and writes four ASCII hex digit characters to consecutive bytes of a global variable buffer, starting from the most significant nibble, rotating the value left by four bits after each digit.
- `find_max_byte_in_buffer`: Scans a fixed run of bytes in a global variable buffer, keeping the largest byte value in a word register, and then returns that maximum plus one multiplied by 1024 in the upper word of d0.
- `frag_move_lea_rts`: Short code fragment that copies 129 to a fixed memory address (2 times in a row), then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to a fixed memory address (2 times in a row), then returns.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `frag_lea_moveq_movea_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 14 into d7, then copies the memory at a0 (advancing a0) to a1, then clears the memory at a1, then loops back while counting down d7, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65535 to a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then clears a fixed memory address (3 times in a row), then returns.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
- `increment_counter_and_process_channels`: Saves all registers, increments a global word and compares it to 6; when equal it clears the counter to zero and calls another routine then returns, otherwise it loops four times calling a channel-processing subroutine with pointers stepping by 8, 16, and 22 bytes respectively across audio parameter tables, then restores all registers and returns.
- `process_pinball_command_byte`: Reads the low nibble of byte 2 of the command structure in a6 and dispatches on it: values 1 and 2 jump out to other code paths; value 3 sets bit 1 of CIAA_PRA, value 4 clears bit 1 of CIAA_PRA, and otherwise returns.
- `frag_lsl_clr_move_lea_cmp_beq_addq_bra`: Short code fragment that shifts d0 left by 1, then clears d1, then copies the memory at an offset from a6 to d1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `copy_word_offset_16_to_six`: Copies the word at offset 16 of the structure in a6 into offset 6 of the structure in a5, then returns.
- `sets_audio_dma_and_copies_channel_2`: Clears a global word, calls another routine once for each of four channels, then writes the accumulated value OR'd with bit 15 to the DMA control register.
- `unpack_channel_state_per_frame`: Clears two words of the structure in a6, copies a long word from the table indexed by d1 when a flag is set, and when the first word is not -3 it unpacks the high nibble of the byte at offset 2 into a table-selected channel record, updating words at offsets 4 through 18 and the volume word through a per-mode adjustment clamped to 0 to 64.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF1

- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF10

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF2

- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:FLIP

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `run_initialization_sequence_and_load`: Saves registers d1 through d7 and a0 through a6 on the stack, then calls eight subroutines in sequence for memory allocation, display setup, interrupt registration, file loading, and segment loading.
- `allocate_graphics_memory_buffers`: Opens two libraries by name, allocates a large chip memory block of about an address bytes and stores pointers to multiple sub-regions at fixed offsets into global variables, then checks available memory and allocates a second buffer (either about an address or an address bytes depending on availability), storing its base pointer and derived sub-region pointers into globals.
- `frag_movea_move_jsr_2`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a1, then copies 3 to d0, then calls another routine, then copies a fixed memory address to a1, then copies 5 to d0, then calls another routine, then copies a fixed memory address to a1, then copies 350 to d0, then calls another routine.
- `frag_movea_move_jsr_3`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a1, then copies a fixed memory address to d0, then calls another routine.
- `frag_movea_move_jsr_4`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a1, then copies an address to d0, then calls another routine.
- `close_library_and_disable_dma`: Loads a library pointer from a global variable into a1, retrieves the system base via the supervisor pointer at absolute address 4, and jumps to the CloseLibrary offset.
- `update_score_and_flipper_data`: Checks a global flag; if nonzero, copies 23 longword pairs from one table to another via a helper routine, then updates two more values.
- `initialize_display_and_copper`: Builds a display data table by copying and incrementing base addresses with offsets of 10240 and 20480 across four iterations, then copies 924 bytes from a source pattern into a buffer.
- `allocate_interrupt_nodes_and_register_2`: Allocates 350 longwords of chip memory via exec.AllocMem, stores the base and a pointer at offset 300 into globals, initializes two IntNode structures (priority 2 with trigger 100 for interrupt 3, then priority 3 for interrupt 5) each with a handler address at offset 18 and an inline data area at offset 14, and registers both via exec.AddIntServer.
- `update_copper_move_list`: Optionally calls another routine when a global flag is nonzero, then loads a pointer from a global variable plus offset 6.
- `read_keyboard_and_update_flags`: Reads the CIAA serial data register, inverts it, and rotates right by one bit.
- `frag_btst_bne_beq_rts_4`: Short code fragment that tests bit 10 of a fixed memory address, then branches if the last result was not zero, then tests bit 10 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_btst_bne_beq_rts_2`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then returns.
- `open_read_and_close_file_2`: Saves all registers, opens a file by calling dos.Open with mode 1005 on a filename from a global pointer, reads up to an address bytes into the buffer specified by the incoming d2 parameter via dos.Read, closes the file handle with dos.Close, restores all registers, and returns.
- `decompress_body_run_length_data`: Saves registers, stores width, height, and a line-length byte from the input structure in a1 into global variables, then scans forward for a four-byte tag.
- `convert_packed_colors_to_words`: Saves registers, calls another routine, then advances the source pointer by 48 bytes.
- `load_palette_from_a1_into_color00`: Saves registers, reads a count from offset 44 of the structure in a1, divides it by three, subtracts one for the loop counter, then converts each three-byte RGB entry into a 16-bit word using nibble shifts and ORs.
- `frag_movem_lea_moveq_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 15 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_lea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a0, then copies d0 to the memory at a0, then copies 240 to d3, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies d0 to the memory at a0, then clears d3, then calls another routine, then restores saved registers from the stack, then returns.
- `run_frame_update_cycle`: Saves registers, then calls a sequence of sub-routines to apply scroll entries, convert colors, copy the display list, blit sprites via coprocessor, and start the copper list by writing a global address to COP1LC. After restoring registers it compares a global counter at offset 2418 with 2 and branches back if equal, repeating the update cycle until the counter differs.
- `execute_display_frame_pipeline`: Saves registers a0-a1, then calls seven sub-routines in sequence to process display commands, draw sprite entries, initialize frame data from a table, apply scroll with raster wait, apply bitplane collision masks, populate a spatial hash table, and blit four screen pairs.
- `apply_scroll_entries_from_table`: Reads a global index, and if non-negative indexes into a table with stride 16 bytes to read pairs of signed scroll offsets and source pointers.
- `convert_packed_colors_for_entry`: Checks a global flag at offset 922; if zero it exits immediately.
- `process_display_command_list`: Reads a global index shifted left by 2 to select a pointer from a table at offset 3372, then walks a linked command list.
- `draw_sprite_type_entries`: Iterates through a linked list of sprite descriptors starting at offset 32 from a base pointer, dispatching each entry to a drawing routine based on the type word at offset 8.
- `copy_display_list_to_buffer`: Sets a global flag to 1, then calls three raster-wait routines for vertical blank synchronization.
- `initialize_frame_from_table_entry`: Clears a global word at offset 926, then reads a global index shifted left by 5 to select a 32-byte entry from a table.
- `append_sprite_entry_to_list`: Writes a sentinel longword, then copies one longword from the source in a0 to the destination in a1.
- `frag_bsr_addi`: Short code fragment that calls another routine, then adds an address to d0.
- `frag_bsr_addi_2`: Short code fragment that calls another routine, then adds an address to d0.
- `frag_movea_move_rts`: Short code fragment that copies the memory at a2 (advancing a2) to a3, then copies d0 to the memory at a3, then copies the memory at an offset from a2 to a3, then copies d0 to the memory at a3, then copies the memory at an offset from a2 to a3, then copies d0 to the memory at a3, then returns.
- `build_multi_segment_sprite_entry`: Copies a header longword, then reads two signed offsets from the source to index into a global data structure.
- `apply_scroll_and_wait_raster`: Reads a global index shifted left by 4 to index into a table of 16-byte entries containing scroll offsets and a source pointer.
- `blit_four_sprites_via_coprocessor`: Calls a setup routine, then configures the Amiga blitter for four iterations: clears BLTAMOD and BLTDMOD, sets BLTCON0 to 9F0 hex, loads source and destination pointers from the argument lists, and triggers a blit of 64 by 20 pixels.
- `load_and_initialize_next_entry`: Increments a global counter at offset 2418.
- `apply_bitplane_collision_mask`: Reads a bitmask from chip memory starting at offset 81920 from a global base pointer, testing bits across multiple planes spaced 20480 bytes apart.
- `populate_spatial_hash_table`: Clears a large table of 4573 longwords at a global pointer to zero.
- `scroll_display_with_beam_sync`: Stores scroll parameters into a local structure, swapping start and end values if bit 31 of the input is set.
- `frag_move_dbra_rts_2`: Short code fragment that copies d0 to the stack, then copies 255 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `frag_bsr_movea_move_bra`: Short code fragment that calls another routine, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to the memory at a0, then copies a fixed memory address to a0, then copies an address to the memory at an offset from a0, then copies an address to the memory at a0, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_3`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_4`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `update_copper_display_sync`: Computes a target beam position by subtracting a global base address from another global value, dividing by 40, multiplying by 256, negating, and adding a constant offset.
- `blit_four_screen_pairs`: Loops four times, each iteration calling a blitter-wait routine before and after configuring the blitter for one copy.
- `frag_movem_lea_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_movem_lea_bra_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `blit_copper_playfield_scroll`: Computes horizontal and vertical scroll offsets from signed parameters in d0 and d1, adjusts source and destination addresses and modulo values accordingly, then waits for the beam to reach a computed vertical position before setting up four copper-move BLT pairs (each pair copying one word) and a four-line bitplane blit with a specific control register value, enabling DMA during the blits and disabling afterward.
- `scroll_display_with_blitter`: Computes a vertical scroll offset from a position value in d3, waits for the beam to reach a target line via VPOSR, then loops four times configuring and starting blit transfers with DMA enabled (DMACON set to 33792), setting BLTAPTH, BLTDPTH, BLTAMOD, BLTDMOD, BLTSIZE, and BPLCON0 registers each iteration.
- `relocate_loaded_data_pointers`: Stores a global base address plus 4 into a pointer variable, then loops 11 times calling a file-loading routine with source and destination pairs from two parallel tables.
- `initialize_audio_channels`: Disables DMA, then loops three times over an audio channel table pointed to by a global pointer array, writing a handler address at offset 0, the value 10 at offset 4, the value 64 at offset 8, and a period computed by dividing an address by a word at offset 32 of a hardware-related structure into offset 6.
- `update_audio_channel_state`: Reads a global channel index, increments it wrapping at 4, computes an interrupt bit for that index, and waits for the corresponding INTREQ bit.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `load_and_run_dos_segment`: Disables DMA, opens dos.library via OldOpenLibrary using a filename string, calls LoadSeg on that library handle with a segment file path, computes the entry point address from the returned segment header, calls it through a function pointer, then unloads the segment with UnLoadSeg.
- `load_score_segment_patch`: Calls LoadSeg via a stored library handle to load a segment, computes its entry point, patches two RTS instructions (20081) at offset 270 and an RTS word (20085) at offset 278 within the loaded segment data, then stores a pointer to offset 430 of the segment into a global variable.
- `frag_move_btst_bne_jmp`: Short code fragment that copies 15 to a fixed memory address, then tests bit 10 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_btst_bne_jmp_2`: Short code fragment that copies 240 to a fixed memory address, then tests bit 10 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_btst_bne_jmp_3`: Short code fragment that copies 3840 to a fixed memory address, then tests bit 10 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jsr_bra`: Short code fragment that calls another routine (5 times in a row), then jumps to another point in the code.
- `frag_move_lea_clr`: Short code fragment that copies a fixed memory address to d7, then loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a1, then clears the memory at an offset from a1.
- `process_flipper_input_and_triggers`: Processes flipper input flags from d7: adjusts two 16-bit counters at offsets 0 and 6 of the structure in a6 by plus or minus 4 within bounds 0 to 8, incrementing corresponding frame counters at offsets 74 and 76 of a1 and calling a blit routine when each reaches 4.
- `decrement_counter_and_copy_pointers`: Decrements a global counter word; if it reaches zero, calls another routine, writes five words (0, 56, 208, 11393, 11457) at offsets 42 through 50 of a structure pointed to by a global pointer, then copies 30 longwords from one table into another using a dbra loop.
- `wait_for_raster_line_5`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `compare_and_update_table_entries`: Checks a global flag at offset 335A and exits if nonzero.
- `update_playfield_scroll_and_blit`: Increments a frame counter stored at offset -1 of the structure pointed to by a6, resetting it every 20 frames; on even frames it decrements a delay byte at (a2) and returns early if still nonzero, otherwise reloads that delay with 4.
- `copy_object_data_from_table`: Uses a global index multiplied by 36 as an offset into a data table at a fixed address, then copies the first longword to two separate globals, loops four times copying longwords into a contiguous block starting at another global, copies two more longwords and one word from subsequent table positions, and clears two trailing words to zero.
- `update_bcd_score_display`: Compares a target BCD value against the current display value; if different, increments the display using two rounds of abcd (add decimal with carry) on packed BCD digits.
- `add_bcd_value_to_score`: Loads a BCD value from d0 into a scratch area, then performs three successive abcd (add decimal with carry) operations to add it digit-by-digit into a multi-byte BCD accumulator starting at a global address.
- `frag_move_andi_lsl_lsr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then masks d0 with 15, then shifts d0 left by 1, then copies d0 to the memory at a1 (advancing a1), then copies the memory at a0 to d0, then masks d0 with 240, then shifts d0 right by 3, then copies d0 to the memory at a1 (advancing a1), then returns.
- `process_scroll_queue_entry`: Reads the current entry from a global scroll queue pointer and compares it against an end sentinel; if they match, the pointer resets to the queue start and two other routines are called.
- `convert_signed_index_to_table`: Tests d0 for sign; if negative, adds 360 to make it positive.
- `frag_adda_move_moveq_add_dbra_rts`: Short code fragment that adds 32 to a0, then copies a0 to d0, then adds 2 to a0, then loads 5 into d1, then adds d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `frag_move_subq_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `scale_colors_to_hardware_registers`: Reads a count from offset 44 of the structure in a1, divides it by 3 minus 1 to get the iteration count, then loops that many times over 16 passes.
- `frag_move_dbra_rts_3`: Short code fragment that copies 12288 to d6, then loops back while counting down d6, then returns.
- `generate_scroll_parameter_table`: Loops with an index in d2 starting at 1, computing a value as the square of the index minus 97.
- `frag_move_jsr_rts`: Short code fragment that copies 160 to d1, then calls another routine (2 times in a row), then returns.
- `blit_four_bitplane_rectangles`: Owns the blitter, computes a source offset from two words at the structure in a1 (bits 4-7 shifted left by one for horizontal position, and a signed vertical value multiplied by 40), then waits until the beam passes a target line read from VPOSR.
- `blit_bitplane_rectangles_in_loop`: Waits until bit 6 of DMACONR is clear, enables DMA via DMACON, then loops d0 times setting BLTAPTH and BLTDPTH from two pointer tables offset by d1, configures both blitter modulo registers to 26, sets the mask to all-ones and control to a fixed pattern, writes a blitter size of 4487 by 255 pixels, then waits again for DMA idle, disables DMA, and calls a library routine through a6.
- `frag_move_dbra_rts_4`: Short code fragment that copies 4096 to d6, then loops back while counting down d6, then returns.
- `frag_move_dbra_rts_5`: Short code fragment that copies 8192 to d6, then loops back while counting down d6, then returns.
- `frag_lea_move_bmi_lsl_movea_jsr_bra`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then copies the memory at a2 (advancing a2) to d0, then branches if the last result was negative, then shifts d0 left by 2, then copies an indexed entry from a1 to a3, then calls the routine whose address is in a3, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_jsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies the memory at a2 (advancing a2) to the memory at a0, then copies 56 to the memory at an offset from a0, then copies 208 to the memory at an offset from a0, then copies 11393 to the memory at an offset from a0, then copies 11457 to the memory at an offset from a0, then returns.
- `store_inverted_word_and_constants`: Calls a raster wait routine, loads the address of a global structure at offset 8924 in chip RAM, reads a 16-bit value from the pointer in a2, stores its bitwise complement into that structure, then writes four fixed 16-bit constants (48, 200, 10865, and 10945) at offsets 4, 8, 12, and 16 of the same structure.
- `frag_jsr_lea_move_rts_2`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies 0 to the memory at a0, then copies 56 to the memory at an offset from a0, then copies 208 to the memory at an offset from a0, then copies 8321 to the memory at an offset from a0, then copies 8385 to the memory at an offset from a0, then returns.
- `frag_jsr_lea_move_rts_3`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies 0 to the memory at a0, then copies 56 to the memory at an offset from a0, then copies 208 to the memory at an offset from a0, then copies 11393 to the memory at an offset from a0, then copies 11457 to the memory at an offset from a0, then returns.
- `frag_move_movea_adda_jsr_rts`: Short code fragment that copies 108 to d0, then copies 164 to d1, then copies a fixed memory address to a0, then adds 32 to a0, then calls another routine, then returns.
- `frag_jsr_subi_cmpi_bls_bra`: Short code fragment that calls another routine, then subtracts 1 from d1, then calls another routine, then compares d1 with 20, then branches if the comparison was lower or same (unsigned), then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `blit_clipped_bitplane_rectangles`: Owns the blitter, reads a word from the structure in a0 and shifts it right by 6 to derive a width, clamping against a second parameter so the blit height does not exceed 300 scanlines.
- `frag_lea_cmpi_beq_move_jsr_bra`: Short code fragment that loads the address of a fixed memory address into a1, then compares the memory at a1 with 65535, then branches if the last result was zero, then copies the memory at a1 (advancing a1) to d0, then copies the memory at a1 (advancing a1) to d1, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_dbra_rts_6`: Short code fragment that copies 6144 to d6, then loops back while counting down d6, then returns.
- `compute_shifted_value_and_store_pair`: Saves registers d0 through d2 and a0, copies d3 into d0, shifts it left by 8 bits, adds 1, calls another routine whose result is stored at offset 36 of the structure pointed to by a0, then adds 256 to that value and stores the sum at offset 44 of the same structure before restoring registers.
- `wait_for_raster_line_6`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `update_ball_physics_and_collisions`: Updates ball position using velocity and gravity calculations stored in a structure, checks for boundary collisions against table segments, processes flipper interactions via joystick input polling, and applies bounce physics with angle adjustments before calling collision resolution subroutines.
- `frag_jsr_bsr`: Short code fragment that calls another routine (4 times in a row).
- `scan_joystick_and_update_display`: Reads the joystick position from JOY0DAT via CIAA_PRA, quantizes the raw value by dividing by four, and uses it as an index into a table of 40-byte entries starting at offset 28 in a chip memory block, toggling two bytes per entry with XOR masks of 2 and 192 to update display elements.
- `delay_two_thousand_iterations`: Loads 2048 into d2 and decrements it in a tight loop until zero, then returns.
- `scroll_display_with_blitter_2`: Loads two words from offsets 4 and 6 of the structure in a1 into d0 and d1, then calls another routine to perform a vertical scroll blit.
- `frag_moveq_move_jsr_dbra_rts`: Short code fragment that loads 20 into d0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loops back while counting down d0, then returns.
- `poll_flags_and_run_subtasks`: Loads the address of a global state block into a1, tests two longwords at offsets 100 and 104; if offset 100 is nonzero it skips ahead, otherwise if offset 104 is zero it returns.
- `frag_move_subq_bne_rts_2`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_lea_clr_bsr`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a6, then clears d7, then calls another routine.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `update_scroll_and_clear_flag`: Loads a global index into d1 and if it is not equal to 11, shifts it left by 2 to index into a table at an absolute address, reading two words as horizontal and vertical scroll parameters.
- `frag_jsr`: Short code fragment that calls another routine.
- `frag_lea_moveq_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads 9 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_clr_jsr_moveq_dbra_rts`: Short code fragment that clears a fixed memory address, then clears d0, then calls another routine, then loads 10 into d0, then calls another routine, then loops back while counting down d0, then clears a fixed memory address (2 times in a row), then returns.
- `process_display_entry_list`: Indexes into a table of pointers using a global index shifted left by 2.
- `load_scroll_offsets_and_blit`: Reads two signed 16-bit scroll offsets from a table indexed by a global variable, stores them into multiple fields of a structure at offset 24552 (including a value of 90 at offset 26), then tail-calls a copper blit routine with the playfield scroll parameters.
- `clear_global_state_fields`: Loads the address of a global data block into a1, then clears 16-bit words at offsets 96, 20, 50, 62, 52, 64, and 68 within that block, writes the constant 196 to offset 66, writes 48 to offset 108, and clears the word at offset 28 before returning.
- `update_playfield_scroll_position`: Updates the playfield scroll state by comparing current target coordinates at offsets 4 and 6 of the structure in a1 against previous values at offsets 0 and 2.
- `frag_tst_beq_movea_bsr`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to a6, then calls another routine, then tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to a6.
- `frag_cmpi_bne_movea_move_jsr_rts`: Short code fragment that compares the memory at a6 with 1, then branches if the last result was not zero, then copies the memory at an offset from a6 to a5, then copies the memory at a5 to d0, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to a0, then calls another routine (2 times in a row), then returns.
- `frag_tst_beq_movea_bsr_2`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to a6, then calls another routine, then tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to a6.
- `process_scroll_command_queue`: Decrements a counter at offset 0 of the frame structure in a6; when it reaches zero, reads a scroll command from a queue pointed to by offset 6, extracts horizontal and vertical offsets and a source pointer, calls the playfield scroll blit routine, and advances through a ring buffer of 24-byte entries.
- `update_bounded_position_counters`: Checks a global flag for value 11 and toggles a second global variable, returning if the result is nonzero.
- `check_ball_table_collisions`: Reads the ball position from the structure in a1, selects one of three table bases using the sign of the second field, then iterates up to 16 entries per table checking each entry's bounding box against the ball position.
- `test_collision_and_compute_bounce`: Masks the low nibble of d0 to index into a pointer table, then ANDs eight longword masks from that table against data at eight offsets in a structure pointed to by a6.
- `compute_bounce_angle_and_collide`: Computes the absolute differences between position fields at offsets 0/2 and target fields at offsets 4/6 of the structure in a1, storing the larger difference at offset 36.
- `process_pinball_boundary_collision`: Reads the ball position from the structure in a1, looks up the corresponding boundary segment from two global index variables into nested tables, and checks whether the ball's Y coordinate falls within the segment's valid range.
- `interpolate_position_from_table_entry`: Stores d0 as a word at offset 0 of the structure in a1, subtracts the word at offset 0 of the source structure in a0 from d0, shifts the result left by 2 to form an index, and reads a word from offset 10 of that indexed entry into offset 2 of a1.
- `scale_value_and_store_offset`: Multiplies the 16-bit value in d1 by 39, shifts right by 7 bits, adds 16, and stores the result as a 16-bit word at offset 36 of the structure in a1, then returns.
- `process_object_collision_response`: Processes a collision event for an object structure in a1 against a boundary table entry resolved from global indices.
- `resolve_collision_with_trajectory_step`: Calls a sub-routine to compute differences, then selects the larger axis difference and computes a slope as that difference multiplied by 128 divided by the other difference.
- `dispatch_entity_update_handler`: Saves all data and address registers, loads three global table addresses into a2, a5, and a6, then tests the word at offset 54 of the structure in a1; if nonzero it branches away to an alternate handler.
- `initialize_or_reset_entity_position`: Checks if a2 is zero, calling a sub-routine if not.
- `advance_object_phase_with_gates`: Checks two global flags before proceeding; if both are nonzero it calls another routine, then tests whether the word at offset 54 of the structure in a1 exceeds 101.
- `initialize_object_position_and_state`: Clears two global variables and the 16-bit field at offset 54 of the structure in a1, copies a word from the address in a6 into offset 26, calls a subroutine, then sets offset 24 to 12.
- `advance_index_and_add_table_value`: Saves d4 and a0, increments a 16-bit counter at offset 60 of the structure in a1 by 2, wraps it to zero if it exceeds 60, then uses that counter as a byte offset into a local table to fetch a 16-bit value and adds it to the word at offset 26 of the same structure.
- `shift_counter_and_shuffle_fields`: Shifts d4 right by 2 bits and stores the result at offset 24 of the structure in a1, copies the word at offset 34 into offset 26, then shuffles several words within the structure: offset 4 to offset 0, offset 0 to offset 8, offset 6 to offset 2, offset 2 to offset 10, and clears the word at offset 28, before restoring all registers from the stack.
- `check_proximity_within_threshold`: Reads a 16-bit value from offset 4 of the structure in a1, subtracts the word pointed to by a3 minus 2, takes the absolute value, and compares it against 4; if greater than 4 it sets bit 2 of the condition code register.
- `frag_andi_rts`: Short code fragment that masks the condition codes with 251, then returns.
- `frag_movem_lea_move_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `process_display_scroll_queue`: Reads bits 0-1 at offset 54 of the structure in a1; if nonzero it returns immediately, otherwise it stores 256 as a word into a global BCD buffer, applies an SBCD adjustment with constant 33033 against a global value, and calls two subroutines.
- `run_object_update_loop`: Loops while a global flag is nonzero, calling another routine each iteration.
- `frag_move_dbra_rts_7`: Short code fragment that copies 28672 to d0, then loops back while counting down d0, then returns.
- `frag_movem_lea_bra_3`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `save_registers_and_branch_to_handler`: Saves all data and address registers onto the stack, loads zero into a2, sets a global word at offset 32238 to 1, tests a global word at offset 32234, and if nonzero branches away.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_4`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_move_bra_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_tst_bne_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `check_flags_then_branch_to_handler`: Saves all data and address registers onto the stack, tests a global word at offset 33374 and branches away if nonzero.
- `process_animation_frame_entries`: Saves all registers, sets a global flag to 1, then iterates over up to 32 entries in a table of 12-byte records indexed by a global counter masked to 5 bits.
- `update_blt_playfield_display`: Saves all registers, calls three subroutines (one of which updates audio channel state), loads a data pointer into a0, calls a fourth subroutine, and restores registers.
- `frag_tst_bpl_move_movea_bra`: Short code fragment that tests the memory at a5 (advancing a5), then branches if the last result was not negative, then copies the memory at a1 (advancing a1) to d2, then copies an indexed entry from a2 to a0, then jumps to another point in the code.
- `advance_playfield_scroll_index`: Advances a 16-bit index at the pointer in a1 by 4, wrapping it to zero when it exceeds 20, then looks up a bitmap address from a table indexed by that value.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_move_dbra_rts_8`: Short code fragment that copies 32768 to d0, then loops back while counting down d0, then returns.
- `frag_movem_lea_bra_5`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_tst_bne_eori_beq_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then tests a fixed memory address, then branches if the last result was not zero, then exclusive-ors 65535 into a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_move_bra_3`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_move_bra_4`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_move_bra_5`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_move_bra_6`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_bra_6`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_move_bra_7`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_move_bra_8`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_move_bra_9`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_bra_7`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_8`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `save_registers_test_flag_and_branch`: Saves all data and address registers onto the stack, loads zero into a2, and tests a global word at offset 32234 branching away if nonzero.
- `frag_lea_bra_6`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_7`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_move_bra_10`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_move_bra_11`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_lea_bra_9`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_move_eori_beq_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then copies 1 to a fixed memory address, then exclusive-ors 65535 into a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_8`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_10`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_move_bra_12`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then copies 1 to a fixed memory address, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_11`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `process_event_queue_entries`: Calls a check routine and if it returns zero, loads two words from offsets 4 and 6 of the structure in a1 as scroll parameters and calls a blit routine.
- `frag_move_clr_rts`: Short code fragment that copies 320 to the memory at an offset from a1, then copies 256 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the top of the stack to d0, then returns.
- `update_flipper_animation_state`: Manages the animation state of a flipper entity by checking its current frame index at offset 27; if active, it advances the frame or resets to an initial state based on global flags and frame limits.
- `frag_movem_lea_bra_12`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_move_bra_13`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a6, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_movem_lea_bra_13`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_14`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `select_entry_from_table_by_index`: Saves all registers, reads a 16-bit value from offset 36 of the structure in a1, clamps it to 15 if larger, divides by 5 and negates then adds 3 to compute a table index scaled by 4.
- `frag_movem_lea_bra_15`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_16`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_17`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_18`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_movem_lea_bra_19`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `initialize_object_on_first_call`: Saves all registers, loads two table pointers into a2 and a5, then tests a longword at offset 90 of the structure in a1.
- `frag_movem_lea_bra_20`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_21`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_22`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_23`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_24`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_25`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_26`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_27`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_28`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_29`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_30`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_31`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_32`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_33`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_34`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_35`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_36`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_37`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_38`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_39`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_40`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_41`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_42`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_43`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_44`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_45`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_46`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_47`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_48`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_49`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_50`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_51`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_52`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_53`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_54`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_55`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_56`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_57`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_58`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_59`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_movem_lea_bra_60`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `compute_bumper_deflection_and_copy`: Computes absolute X and Y deflection distances from a pointer plus 13 minus ball position, checks the Y distance against a threshold table, then calls audio update, BCD score display, angle computation, and bitplane copy/mask routines.
- `compute_bumper_angle_and_update`: Reads a global word value, optionally converts it via another routine, then computes an angle by scaling with a left-shift of 7 and unsigned division by a register value.
- `frag_neg_addi_bra`: Short code fragment that negates d1, then adds 180 to d2, then jumps to another point in the code.
- `initialize_object_position_and_masks`: Tests d4 for sign; if negative it negates d1, subtracts d2 from 360, stores the result at offset 26 of the structure in a1, and calls another routine.
- `copy_and_mask_bitplane_data`: Copies twelve longwords from a source table at offset 4954 of a global base into a destination area, then loops nine times masking each destination longword with the bitwise complement of a source word shifted left by the low nibble of a field at offset 16 of the structure in a1.
- `frag_tst_bpl_move_bra`: Short code fragment that tests d3, then branches if the last result was not negative, then copies 357 to the memory at an offset from a1, then copies 18 to d0, then copies 0 to d1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 183 to the memory at an offset from a1, then copies 65518 to d0, then copies 0 to d1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 32 to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 80 to d0, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 256 to d0, then jumps to another point in the code.
- `update_audio_channel_state_3`: Reads a global channel index, increments it wrapping at 4, computes an interrupt bit for that index, and waits in a loop until the corresponding interrupt request bit is acknowledged before proceeding.
- `frag_move_cmp_beq_adda_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then compares d0 with the memory at a3, then branches if the last result was zero, then adds 28 to a5, then jumps to another point in the code.
- `frag_movea_move_jsr_neg_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a3 to d0, then copies the memory at an offset from a3 to d1, then calls another routine (2 times in a row), then copies the memory at an offset from a5 to a0, then calls another routine, then negates the memory at an offset from a3, then copies a3 to the memory at a5, then returns.
- `frag_tst_beq_adda_cmpi_bne_move_rts`: Short code fragment that tests the memory at a6, then branches if the last result was zero, then adds 28 to a6, then compares the memory at a6 with an address, then branches if the last result was not zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies a4 to the memory at an offset from a1, then returns.
- `frag_move_rts`: Short code fragment that copies a4 to the memory at an offset from a1, then returns.
- `traverse_linked_list_entries`: Tests the pointer at offset 24 of the structure in a5; if nonzero it walks forward through linked entries starting eight bytes in, checking each entry's first longword for zero and its second for minus one.
- `initialize_linked_list_and_blit_tiles`: Checks a flag word; if zero it sets it to 1, then walks a linked list starting from a global pointer storing the value of a5 into each node and advancing a5 by 16 until a sentinel value of -2 is found.
- `frag_lea_bra_9`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_lea_bra_10`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_11`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_12`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_13`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_14`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_15`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_16`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_17`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_18`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_19`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_cmpi_bcs_lea_bra`: Short code fragment that compares the memory at an offset from a1 with 180, then branches if the carry flag is set, then loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_bsr_move_jsr_lea_jmp`: Short code fragment that calls another routine, then copies 80 to d0, then calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_bsr_move_jsr_lea_jmp_2`: Short code fragment that calls another routine (2 times in a row), then copies 80 to d0, then calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `compute_bitplane_masks_and_blend_layers`: Saves all registers, reads two words from offsets 0 and 2 of the structure in a3, calls a blit routine with them, negates offset 2, extracts nibbles to index into two lookup tables producing mask values in d0 and d5.
- `blend_bitplane_layers_with_masks`: Computes a byte offset from fields at offsets 0 and 2 of the structure in a3, then loops over nine base pointers loaded from a table.
- `frag_lea_bra_20`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_21`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_22`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_23`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_24`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bsr_move_jsr_jmp`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine (2 times in a row), then copies 32 to d0, then calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_25`: Short code fragment that loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_lea_bra_26`: Short code fragment that loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_lea_bra_27`: Short code fragment that loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_lea_bra_28`: Short code fragment that loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_lea_bra_29`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_30`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_31`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_32`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_33`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_34`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_35`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_36`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_37`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_38`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_39`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_lea_bra_40`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `dispatch_ball_collision_response`: Damps the velocity field at offset 36 of the structure in a1 by one quarter, then checks whether the coordinate difference from the object in a3 equals 16 and branches to a special handler if so.
- `frag_cmpi_bhi_bra`: Short code fragment that compares d0 with 180, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `frag_cmpi_bcc_tst_beq_bra`: Short code fragment that compares d0 with 180, then branches if the carry flag is clear, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bcs_bhi_bra`: Short code fragment that compares d0 with 90, then branches if the carry flag is set, then compares d0 with 270, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `frag_cmpi_bcc_bhi_bra`: Short code fragment that compares d0 with 270, then branches if the carry flag is clear, then compares d0 with 90, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `compare_angle_and_adjust_counter`: Reads the word at offset 34 of the structure in a1 into d0, negates it, adds 180, and calls another routine.
- `increment_counter_and_check_match`: Increments the word at offset 0 of the structure in a1 by one, adds 20 to d0, and copies the word at offset 36 to offset 24.
- `frag_move_sub_clr_rts`: Short code fragment that copies 360 to d0, then subtracts the memory at an offset from a1 from d0, then copies d0 to the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then returns.
- `check_distance_thresholds_for_response_2`: Compares the word at offset 38 of the structure in a1 against 150, then computes horizontal and vertical differences from coordinates pointed to by a3 using thresholds of 11 or 5 depending on that comparison.
- `frag_move_sub_jsr_bra`: Short code fragment that copies 270 to d0, then subtracts the memory at an offset from a1 from d0, then calls another routine, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `check_distance_thresholds_for_response`: Computes the difference between the word at offset 38 of the structure in a1 and the word pointed to by a3 minus 5 into d0, and the difference between offset 40 and offset 2 of a3 into d1.
- `compute_offset_and_check_list_pointer`: Computes 272 minus the word at offset 34 of the structure in a1 into d0, then checks if the word at offset 36 is greater than 4.
- `update_position_and_compute_offset_from`: Computes 450 minus the word at offset 34 and checks if offset 36 exceeds 4; if so it walks a linked list via a global pointer, calls a subroutine with the computed value, stores results at offsets 26 and 28, copies fields from offsets 0 and 2 to 8 and 10, and sets offset 24.
- `check_speed_threshold_and_dispatch`: Reads the word at offset 40 of the structure in a1, subtracts the word at offset 2 of the structure in a3, and compares the result with 6; if it is greater than 6, loads two table addresses into a0 and a2 and jumps to a shared handler.
- `compute_offset_and_load_coordinates_from`: Tests the word at offset 68 of the structure in a1; if zero, it uses the word at offset 66 as an index into a table to load coordinates, subtracts 6 from the loaded value and computes the difference with offset 16.
- `compute_offset_and_load_coordinates`: Computes a horizontal difference from offsets 4 and 16 and a vertical difference from offsets 6 and 18 of the structure in a1, clamps the horizontal value by the absolute vertical value, then multiplies by minus four and adds to a global offset at offset 66.
- `adjust_angle_with_deadzone_checks`: Calls two subroutines with fixed addresses loaded into a0.
- `frag_cmpi_bhi_addi_bra`: Short code fragment that compares d1 with 20, then branches if the comparison was higher (unsigned), then adds 20 to d0, then jumps to another point in the code.
- `frag_cmpi_bcc_addi_bhi_subi_bra`: Short code fragment that compares d1 with 65356, then branches if the carry flag is clear, then adds 360 to d1, then compares d1 with 20, then branches if the comparison was higher (unsigned), then subtracts 20 from d0, then jumps to another point in the code.
- `adjust_timer_and_decay_value`: If d1 is greater than unsigned 65516 it subtracts 20 from d0, then stores d0 at offset 26 of the structure in a1.
- `compare_positions_and_increment_counter`: Calls two subroutines with fixed addresses in a0.
- `increment_counter_decay_and_check_match`: Increments the word at offset 0 of the structure in a1, adds 20 to d0, then decays the value at offset 36 by subtracting one quarter of it and copies the result to offset 24.
- `frag_tst_bmi_cmpi_bcs_subi_bra_addi_rts`: Short code fragment that tests d0, then branches if the last result was negative, then compares d0 with 360, then branches if the carry flag is set, then subtracts 360 from d0, then jumps to another point in the code, then adds 360 to d0, then jumps to another point in the code, then returns.
- `frag_tst_bne_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `check_position_match_and_set_angle`: Calls a subroutine with a fixed address in a0.
- `call_subroutine_and_decay_value`: Loads 450 minus the word at offset 34 of the structure in a1 into d0, calls another routine via bsr, and stores the result at offset 26.
- `reset_flipper_state_and_sync`: Calls two subroutines with d0 set to 1 and a global data pointer in a0, then computes offset 26 of the structure in a1 as 365 minus the value at offset 34.
- `step_through_offset_table`: Increments the word at offset 50 of the structure in a1; if it equals one it branches to another routine.
- `frag_cmpi_bhi_move_bra`: Short code fragment that compares the memory at an offset from a1 with 2, then branches if the comparison was higher (unsigned), then copies 12 to the memory at an offset from a1, then copies 338 to the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `clear_field_and_call_subroutine`: Clears the word at offset 50 of the structure in a1, negates the word at offset 34, adds 315 to it, calls another routine via bsr, and stores the result at offset 26.
- `update_position_from_offset_table`: Increments a counter at offset 31 of the structure pointed to by a1, then uses it as an index into a word-sized offset table to compute a new position value stored at offsets 0 and 4, with a secondary derived value written to offsets 1 and 5.
- `advance_counter_and_compute_position`: Increments a word counter at offset 62 of the structure in a1, then uses it as an index into a lookup table to retrieve two signed offsets.
- `frag_cmpi_bhi_move_bra_2`: Short code fragment that compares the memory at an offset from a1 with 2, then branches if the comparison was higher (unsigned), then copies 12 to the memory at an offset from a1, then copies 202 to the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `reset_state_and_normalize_angle`: Clears the word at offset 62 of the structure in a1, negates the value at offset 34, adds 405 to it, calls a normalization routine that wraps the result into a 0-359 range, stores the result at offset 26, halves the word at offset 36 and stores it at offset 24, copies position values from offsets 0 and 2 into offsets 8 and 10, and clears the word at offset 28.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (lea.l, lea.l) and then falls through into the code that follows, with no return of its own.
- `compare_positions_and_adjust_speed_from`: Compares words at offsets 0 and 12, and offsets 2 and 14 of the structure in a1.
- `bounce_ball_from_table_entry`: Compares d0 against a word in a table indexed by d1 and branches if unsigned lower or same.
- `frag_move_sub_lsr_add_addi_cmp_bcc_subq`: Short code fragment that copies the memory at an offset from a3 to d1, then subtracts the memory at a3 from d1, then shifts d1 right by 1, then adds the memory at a3 to d1, then adds 6 to d0, then compares d0 with d1, then branches if the carry flag is clear, then subtracts 1 from the memory at an offset from a1, then copies 225 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_addq_move_bra`: Short code fragment that adds 1 to the memory at an offset from a1, then copies 315 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_bra_41`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_lea_bra_42`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_lea_bra_43`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_move_sub_cmpi_bhi_lea_bra`: Short code fragment that copies the memory at an offset from a1 to d2, then subtracts the memory at an offset from a3 from d2, then compares d2 with 6, then branches if the comparison was higher (unsigned), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `frag_lea_bra_44`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `check_speed_threshold_and_branch`: Reads the word at offset 40 of the structure in a1, subtracts the word at offset 2 of the structure in a3, and compares the result with 6; if the difference is greater than 6 it branches to a shared handler after loading two table addresses into a0 and a2.
- `frag_lea_bra_45`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then jumps to another point in the code.
- `reset_flippers_and_load_table`: Clears a global variable, calls another routine with a pointer argument, then sets offset 26 of the structure in a1 to 90 and shifts offset 36 right by one bit; if the result is nonzero it copies that value into offset 24, writes two constants (225 and 199) at offsets 0 and 2, mirrors them to offsets 8 and 10, clears offset 28, and returns.
- `frag_move_lsr_sub_bra`: Short code fragment that copies the memory at an offset from a1 to d0, then shifts d0 right by 2, then subtracts d0 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_lsr_sub_bra_2`: Short code fragment that copies the memory at an offset from a1 to d0, then shifts d0 right by 2, then subtracts d0 from the memory at an offset from a1, then jumps to another point in the code.
- `reset_ball_with_fixed_value`: Loads 90 into d0, calls a subroutine with a global data pointer in a0, then subtracts the word at offset 34 of a1 from d0 and calls another routine.
- `frag_move_bra_7`: Short code fragment that copies 270 to d0, then jumps to another point in the code.
- `match_flipper_angle_boundaries`: Calls an audio synchronization routine, then reads words from the structure in a3 at offsets 0, 2, and 4 and compares them against values at offsets 38 and 40 of the structure in a1 to detect boundary crossings.
- `frag_addq_cmp_beq_move_subq_bne_bra`: Short code fragment that adds 1 to d0, then compares d0 with the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a3 to d0, then subtracts 1 from d0, then compares d0 with the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `check_angle_bounds_and_mirror_for_flipper`: Increments d1 and compares it with the word at offset 40 of the structure in a1, then decrements the word at offset 6 of a3 by 1 and compares again.
- `frag_move_cmpi_bcc_bhi_bra`: Short code fragment that copies 90 to d0, then compares the memory at an offset from a1 with 270, then branches if the carry flag is clear, then compares the memory at an offset from a1 with 135, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `check_angle_bounds_and_set_minimum_for`: Increments d1 and compares it with the word at offset 40 of the structure in a1, then decrements the word at offset 6 of a3 by 1 and compares again.
- `frag_cmpi_bcs_bhi_move_bra`: Short code fragment that compares the memory at an offset from a1 with 180, then branches if the carry flag is set, then compares the memory at an offset from a1 with 270, then branches if the comparison was higher (unsigned), then copies 270 to d0, then jumps to another point in the code.
- `adjust_angle_and_decay_speed`: Subtracts the value at offset 34 from 180, calls a normalization routine on the result, and stores it at offset 26.
- `update_angle_and_decay_speed_with_bounds`: Loads a table address into a6, calls another routine, then checks the state word at offset 40 against specific values (111, 112, 154, 155) and bounds from a3.
- `check_bounds_and_adjust_speed_up`: Compares d1 against bounds stored at offsets 2 and 4 of a structure in a6, branching out if d1 is outside the range.
- `frag_subi_bra`: Short code fragment that subtracts 90 from d0, then jumps to another point in the code.
- `check_bounds_and_adjust_speed_down`: Compares d1 against bounds stored at offsets 6 and 8 of a structure in a6, branching out if d1 is outside the range.
- `frag_addi_subq_bra`: Short code fragment that adds 90 to d0, then subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a6, then copies 0 to d7, then jumps to another point in the code.
- `bounce_angle_near_boundaries`: Reads the word at offset 34 of the structure in a1 and checks whether its absolute distance from 270 or from 90 is within 10; if so, it adjusts that value by plus or minus 20 based on a comparison with a target angle.
- `frag_move_cmp_beq_subi_bra`: Short code fragment that copies the memory at an offset from a1 to d0, then compares d0 with the memory at a3, then branches if the last result was zero, then subtracts 20 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 20 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_cmp_beq_subi_bra_2`: Short code fragment that copies the memory at an offset from a1 to d0, then compares d0 with the memory at an offset from a3, then branches if the last result was zero, then subtracts 20 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_addi_bra_2`: Short code fragment that adds 20 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_offset_and_load_coordinates_2`: Tests the word at offset 68 of the structure in a1; if zero, it uses the word at offset 108 as an index into a table to load coordinates, subtracts 6 from the loaded value and computes the difference with offset 16.
- `select_table_entry_by_offset`: Computes an index from velocity deltas at offsets 4/6 and 16/18 of the structure in a1, clamps it against offset 108, looks up a two-word entry from a table, stores it into offsets 0 and 2, decrements both by 6, copies them to offsets 8 and 10, clears offset 28, copies offset 36 to offset 24, then computes a value from the original offset-0 word via multiply/divide constants and stores it at offset 26.
- `compute_bounce_speed_with_dead_zone`: Calls a subroutine with a global pointer in a0, then computes a value from the word at offset 4 of a3 minus offset 38 of a1, scaled by multiply-by-58 and divide-by-10, adds 180, subtracts offset 34, and calls another routine.
- `frag_cmpi_bhi_addi_bra_2`: Short code fragment that compares d1 with 20, then branches if the comparison was higher (unsigned), then adds 20 to d0, then jumps to another point in the code.
- `frag_cmpi_bcc_addi_bhi_subi_bra_2`: Short code fragment that compares d1 with 65356, then branches if the carry flag is clear, then adds 360 to d1, then compares d1 with 20, then branches if the comparison was higher (unsigned), then subtracts 20 from d0, then jumps to another point in the code.
- `decrement_speed_conditionally`: Compares d1 against negative 20; if unsigned greater (meaning d1 is in the range -20 to -1), subtracts 20 from d0 and stores the result at offset 26 of the structure in a1.
- `reset_flipper_with_source_offset`: Calls two subroutines with d0 set to 1 and a global data pointer in a0, then computes offset 26 of the structure in a1 as 365 minus the value at offset 34 via another routine call.
- `reset_flipper_state_and_return`: Tests a global word flag; if nonzero, runs a frame update cycle, resets two global variables at offsets 82 and 86 of a state block to zero, clears the global word flag, restores the return address from the stack, and jumps to the caller's continuation routine.
- `update_scroll_position_loop`: Reads a word from the pointer in a3, adds 4, sets d5 to negative 13, loads scroll coordinates from offsets 4 and 6 of a1 into d0 and d1, calls two subroutines with those values and a global address, then copies offsets 0 and 2 back to offsets 4 and 6.
- `frag_cmp_beq_subq_bra`: Short code fragment that compares d1 with d5, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_dbra_rts_9`: Short code fragment that copies 12288 to d0, then loops back while counting down d0, then returns.
- `frag_move_cmp_beq_bra`: Short code fragment that copies the memory at an offset from a1 to d0, then compares d0 with the memory at a3, then branches if the last result was zero, then compares d0 with the memory at an offset from a3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bls_bcc_bra`: Short code fragment that compares the memory at an offset from a1 with 45, then branches if the comparison was lower or same (unsigned), then compares the memory at an offset from a1 with 315, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_cmpi_bhi_bra_2`: Short code fragment that compares the memory at an offset from a1 with 225, then branches if the comparison was higher (unsigned), then jumps to another point in the code.
- `run_flipper_table_loop`: Saves all registers, copies 924 bytes of display data and 750 bytes of COP data into work buffers, enables DMA channels, then enters a loop that polls CIAA port A bit 6 for joystick input while calling display-update subroutines.
- `initialize_two_entries_conditionally`: Tests a global word; if zero, loads a base address, indexes by d0 shifted left 3, reads two longwords from the table and passes each with a corresponding global value to another routine via calls.
- `frag_move_jsr_movea_jmp`: Short code fragment that copies 6 to d0, then calls another routine, then copies d1 to a1, then copies 6 to d0, then jumps to another point in the code.
- `copy_bitmaps_and_handle_input`: Copies 750 bytes from one global pointer to a local buffer in a second loop of 924 bytes, then tests a global word and if nonzero decrements two counters, adjusts a source pointer by subtracting 3, pushes a value onto the stack, and calls a routine.
- `compute_and_update_record_index`: Clamps a global word between 40 and 256, quantizes it by shifting right 3, subtracting 5, dividing by 3, multiplying by 3, and adding 4.
- `toggle_bytes_across_record_array`: XORs byte at offset 0 with 3 and bytes at offsets 1 through 3 with 255 at the pointer in a0, then advances a0 by 40 decimal.
- `insert_item_into_sorted_table`: If a global flag at offset 49052 is nonzero, loads a value from a global variable and searches backward through a five-entry pointer table to find the insertion position.
- `copy_bitmap_rows_conditionally`: Loops four times, reading a pointer from the table in a0 each iteration.
- `copy_bitmap_rows_to_display_buffer`: Adds a global offset to both a1 (destination) and a2 (source), then copies 20 rows of 3 bytes each from source to destination with a stride of 38 decimal, clearing bit 0 of the third byte in each row.
- `initialize_table_entries_in_loop`: Reads a longword from the pointer in a0 into d0, clears three global variables at offsets 13130, 13134, and 13126, then calls an initialization routine with that value.
- `frag_move_dbra_rts_10`: Short code fragment that copies 4096 to d0, then loops back while counting down d0, then returns.
- `shift_word_array_and_copy_table`: Loads a pointer from a global, skips 6 bytes, stores the first word into a global variable, then shifts 8 words downward through each of 5 blocks of 64 bytes by moving each word to the slot 8 bytes earlier.
- `read_mouse_axes_into_state`: Reads the low byte of the JOY0DAT hardware register (mouse X movement) and passes it along with a pointer to a global structure to another routine that stores the value at offset 4 of that structure and computes a difference from the previous value.
- `apply_delta_with_wrapping_and_clamp`: Reads the previous value at offset 4 of the structure in a0, stores d0 there, and computes the difference.
- `install_cop1lch_from_table`: Sets the COP jumper on a global pointer, copies 140 bytes from a table at offset C9EE into the buffer it points to, then restores the jumper and calls another routine.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF3

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF11

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF12

- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF4

- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF5

- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF6

- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF7

- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:money

- `frag_movem_bsr_move_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies an address to a fixed memory address, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `decode_rle_to_bitmapped_screen`: Copies bytes from a source table into a work buffer, then decodes RLE-compressed data by reading control words that specify literal runs or repeat-run lengths, expanding them into a bitmapped image buffer at offset a fixed address.
- `store_byte_and_shift_word`: Pops a longword from the stack into d0, stores its low byte to d7 and writes that word to the address in a5, then sets the CCR extend flag via move and rotates d0 right through carry by one bit before returning.
- `count_set_bits_in_word`: Shifts a 32-bit value from d0 right one bit at a time, decrementing a counter in d1 each iteration, and accumulates the shifted-out bits into d2 via rotate-left-through-carry.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:COLF9

- `fall_through_entry_5`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, btst.l) and then falls through into the code that follows, with no return of its own.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:PM-SCOREFINAL

- `wait_for_port_message_2`: Finds the current task, returns zero immediately if a field at a fixed offset in that task is non-zero, otherwise opens a library into a global variable, waits on the task's message port, stores the received message in a global variable, calls a routine through a function pointer read from the library base, then forbids multitasking and replies to the stored message.
- `open_libraries_and_run_main_loop`: Opens graphics.library, iff.library, and intuition.library (with tag list of 14 entries), storing each library pointer into consecutive global variables.
- `initialize_system_and_screen`: Stores a byte from offset 470 of a data block into a global variable, calls another routine to get a base address, then fills fourteen consecutive longword slots in a global table with running pointer values.
- `convert_word_to_hex_digits_2`: Takes the word in d0 and writes four ASCII hex digit characters to consecutive bytes of a global variable buffer, starting from the most significant nibble, rotating the value left by four bits after each digit.
- `find_max_byte_in_buffer_2`: Scans a fixed run of bytes in a global variable buffer, keeping the largest byte value in a word register, and then returns that maximum plus one multiplied by 1024 in the upper word of d0.
- `frag_move_lea_rts_2`: Short code fragment that copies 129 to a fixed memory address (2 times in a row), then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to a fixed memory address (2 times in a row), then returns.
- `frag_bsr_moveq_rts_2`: Short code fragment that calls another routine, then loads 0 into d0, then returns.
- `frag_lea_moveq_movea_clr_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads 14 into d7, then copies the memory at a0 (advancing a0) to a1, then clears the memory at a1, then loops back while counting down d7, then returns.
- `frag_lea_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65535 to a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then clears a fixed memory address (3 times in a row), then returns.
- `frag_lea_clr_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then returns.
- `frag_movem_addq_cmpi_bne_clr_bsr_rts`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was not zero, then clears a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `loops_over_four_audio_channels`: Loops four times with a counter starting at 3 and decrementing to zero, each pass calling a routine with the counter and the current pointer into the audio channel location registers, which advance by 4 bytes per pass.
- `clamp_audio_channel_volume`: Reads a 16-bit value from offset 0 of the structure in a4, branching out if zero or negative; otherwise adds it to the word at offset 2, compares that sum against the word at offset 4, and stores the smaller of the two as both the new value at offset 2 and into the word at offset 6 of the structure in a5.
- `frag_add_move_cmp_blt_bra`: Short code fragment that adds d0 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then compares d1 with d0, then branches if the comparison was less, then copies d1 to d0, then jumps to another point in the code.
- `dispatch_on_low_nibble_type`: Reads the byte at offset 2 of the structure in a6, masks it with the low nibble (bits 0-3), and branches to one of six handlers based on whether the result equals 1, 2, 3, 4, 7, or 8.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then returns.
- `look_up_value_in_table`: Clears the word at offset 0 of the structure in a4, copies the word at offset 0 of the structure in a6 to offset 2 of that structure, then extracts the low nibble of byte 3 from the source structure and stores it (negated if a flag is nonzero) into offset 0.
- `frag_lsl_tst_bne_neg_move_rts`: Short code fragment that shifts d2 left by 1, then tests d4, then branches if the last result was not zero, then negates d2, then copies an indexed entry from a0 to d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_move_rts_2`: Short code fragment that copies d0 to the memory at an offset from a4, then returns.
- `frag_st_bra`: Short code fragment that sets d4 to all ones, then jumps to another point in the code.
- `frag_lea_moveq_move_subq_lsl_movea_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies a fixed memory address to d0, then subtracts 1 from d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `search_table_for_matching_word`: Doubles d0 to form a byte offset, loads the word at offset 16 of the structure in a6 into d1, then scans a table starting at absolute address 2460 comparing each word entry against d1.
- `frag_clr_move_lsr_bra_2`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra_2`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a6 to d2, then copies d2 to the memory at an offset from a5, then returns.
- `frag_clr_move_lsr_cmpi_beq_add_rts`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then compares d0 with 0, then branches if the last result was zero, then adds d0 to the memory at a6, then copies the memory at a6 to the memory at an offset from a5, then returns.
- `frag_clr_move_andi_cmpi_beq_sub_rts`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with 0, then branches if the last result was zero, then subtracts d0 from the memory at a6, then copies the memory at a6 to the memory at an offset from a5, then returns.
- `sets_audio_dma_and_copies_channel`: Clears a global word, calls another routine once for each of four audio channels advancing pointers by fixed increments, then writes the accumulated value OR'd with bit 15 to the DMA control register at a fixed address.
- `initialize_audio_channel_state`: Reads a channel descriptor from a table indexed by d1, extracts a sound effect number from the upper nibble of byte 2, and loads sample pointer, length, volume delta, and sustain data from parallel tables into the channel structure in a6.
- `update_audio_channel_volume`: Adds a running total from d3 to the longword at offset 4 of the structure in a6, stores the result at offset 10, and loads a word from a table indexed by d4 into offset 14; then reads the low nibble of the byte at offset 2 and dispatches on values 5 and 6 to either increase the total (clamping it to 64) or decrease it (clamping to zero), storing the final volume word at offset 2 of the structure in a5.
- `update_audio_channel_state_2`: Reads a byte from offset 3 of the source structure in a6, adds it to a running total in d3, and clamps that total to a maximum of 64 before storing it at offset 8 of the destination structure in a5.
- `update_single_audio_channel_dma`: Tests whether the word at the address in a6 is nonzero; if so it clears the word at a4, copies that word to offset 16 of the source structure, writes the value at offset 20 to the DMA control register at a fixed address, and busy-waits on a countdown from 300 using d7.
- `frag_move_or_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5 (3 times in a row), then copies the memory at an offset from a6 to d0, then merges d0 into a fixed memory address, then returns.

### Pinball Magic (1989)(Loriciel)[cr PNA].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_copper_list_and_dma`: Builds a copper list and a table of display values in memory, clears a block of memory and writes the custom chip registers to set up the copper, DMA and interrupt enables.
- `wait_and_program_blitter`: Swaps two stored values, waits until the blitter busy flag clears, then writes blitter registers with masks and a fixed control word for a copy operation.
- `program_blitter_row_entries`: Waits until the blitter is idle, writes mask and control values into its registers, then programs a sequence of row address entries computed from the inputs.
- `advance_cursor_copy_record`: Counts down a delay counter and, every seventh call, advances a cursor through a byte table to its next entry.
- `program_blitter_fill_setup`: Waits for the blitter to become idle, then writes zero and constant words to its registers and address values to its pointer fields, setting up a fixed blit.
- `update_wave_offsets_table`: Updates a table of positions with wrap-around steps, reversing their direction on a periodic counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_bsr_rts`: Short code fragment that pauses for one no-operation step (2 times in a row), then calls another routine, then returns.
- `fill_pointer_table_from_base`: Loads a PC-relative address into a0, stores a byte from offset 470 of that block into a global variable, calls another routine to obtain a base address, adds it plus a constant offset of 600 to a0, then loops fourteen times storing the running pointer value into consecutive longword slots in a table pointed to by a1 while advancing a0 through offsets read from a second table pointed to by a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `close_library_and_reset_display_2`: Calls five subroutines in sequence, then writes the value at offset 38 of a global data block into the copper first-location register, clears the copper jump register, sets DMA control to 33520 and then to 15, and finally closes a library through the system base pointer.
- `allocate_display_and_play_buffers`: Opens two libraries by name, allocates approximately an address bytes of chip memory and subdivides it into a bitmap plane area plus multiple sub-region pointers stored in global variables, then checks available memory to choose between two allocation sizes for a second buffer and fills a table of ten stride offsets from a size table.
- `free_memory_and_remove_interrupts`: Loads the exec base from a system variable, then calls exec.RemIntServer three times with interrupt types 3 and 5 using addresses stored in two global variables, followed by a call to exec.FreeMem with type 350 on the address at the first global variable.
- `frag_movea_move_jsr_5`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a1, then copies a fixed memory address to d0, then calls another routine.
- `frag_movea_move_jsr_6`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to a1, then copies an address to d0, then calls another routine.
- `close_library_and_reset_display`: Loads a library pointer from a global variable into a1 and tail-calls exec.CloseLibrary through the system base.
- `update_flipper_counters_and_exit`: If a global flag is nonzero, copies 23 entries from one table to another via a helper, then two more single-entry copies.
- `initialize_display_and_coppper_lists`: Builds a chain of eight bitplane data entries in a global table by copying each longword, adding 10240 to it, and storing the result at successive offsets.
- `allocate_interrupt_nodes_and_register`: Allocates 350 longwords of chip-resident memory via exec.AllocMem, stores the base pointer and a second pointer at offset 300 into global variables, initializes two IntNode structures (priority 2 with trigger 100 for interrupt 3, then priority 3 for interrupt 5) each pointing to a handler routine at offset 18 and an inline data area at offset 14, and registers both via exec.AddIntServer.
- `update_copper_list_from_palette`: Tests a global word and optionally calls another routine, then loads the copper list base address from a global pointer plus offset 6.
- `frag_lea_move_clr_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at a1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then copies the memory at a1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then clears d0, then returns.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 7 into d0, then copies the memory at a1 to the memory at a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then adds 8 to a0, then loops back while counting down d0, then loads 0 into d0, then returns.
- `read_keyboard_and_set_flag`: Loads the address of a lookup table into a0, reads byte 0 of the CIAA data register A at a fixed address into d0, complements it, rotates right by 1, and if the carry is clear branches to another routine.
- `frag_andi_move_bmi_bclr_clr_rts`: Short code fragment that masks d0 with 127, then copies an indexed entry from a0 to d0, then branches if the last result was negative, then clears bit d0 of a fixed memory address, then clears d0, then returns.
- `frag_btst_bne_beq_rts_5`: Short code fragment that tests bit 10 of a fixed memory address, then branches if the last result was not zero, then tests bit 10 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_btst_bne_beq_rts_3`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then returns.
- `open_read_close_file`: Opens a file via the DOS library using a filename pointer in d1 and access mode 1005, reads up to an address bytes into a buffer whose address is passed on the stack at offset 12, then closes the file and restores registers.
- `decompress_body_chunk_data`: Searches for a four-byte marker in the source data pointed to by a1, then iterates over rows of 40 bytes each, decoding RLE-style run-length or literal byte sequences from the chunk into a destination buffer indexed through a table of row pointers.
- `convert_packed_pixels_to_words`: Calls another routine to set up a source pointer, then loops 32 times reading three bytes at a time and packing them into a 16-bit word (shifting the first byte left by 4 and OR-ing with the high nibble of the third byte), writing each word to consecutive addresses through a0.
- `load_palette_into_color_registers`: Reads a count from offset 44 of the structure in a1, divides by 3, then loops that many times converting three-byte RGB entries starting at offset 48 into 16-bit words and writing them sequentially to the COLOR00 hardware register.
- `frag_movem_lea_moveq_clr_dbra_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 15 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_lea_move_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a0, then copies d0 to the memory at a0, then copies 240 to d3, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_jsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies d0 to the memory at a0, then clears d3, then calls another routine, then restores saved registers from the stack, then returns.
- `render_frame_and_update_copper`: Saves registers, calls multiple display-list building subroutines with two global table pointers loaded into a0 and a1, writes a global pointer to the COP1LCH hardware register at address a fixed address, then calls additional blitter and copper-update routines; if a global state variable equals 2 it skips a second block of five more subroutine calls before restoring registers and returning.
- `blit_scroll_entries_with_source`: Reads a global index, uses it to select a 16-byte entry from a table, then loops while the first word of that entry is nonzero, reading two words as parameters and a pointer from a second table, calling a blit routine each iteration.
- `convert_packed_pixels_for_entry`: Checks a global flag at offset 2346; if nonzero, reads a global index, shifts it left by 3 to select a pointer from a table of pointers, loads a source address from another global plus 6, and calls the pixel-to-word conversion routine.
- `process_display_list_sentinel_entries`: Indexes into a table at a fixed address using a global index shifted left by 2, then walks entries checking for sentinel values of -1 or -2; for valid entries it reads two longword parameters and calls two subroutines per entry, advancing 16 bytes each time.
- `draw_objects_by_type_dispatch`: Iterates through a list of object descriptors indexed by a global counter, checking each object's type field at offset 8 and calling a drawing routine with coordinates from lookup tables or fixed constants depending on whether the type is below 128, between 132 and 152, or equal to 580.
- `copy_block_with_raster_sync`: Sets a global flag to 1, calls raster-wait routines for vertical blank timing, then copies 32 longwords from a source pointed to by a global variable into a destination pointed to by another global variable, bookending the copy with sentinel values of negative two.
- `build_display_lists_and_copy_table`: Clears a global flag at offset 2350, checks a table entry for sentinel -1, conditionally calls several display-list building subroutines with different destination pointers, writes a sentinel longword before the coplist pointer, then copies 30 longwords from one table to another in a loop.
- `build_display_list_entry`: Writes a sentinel longword, copies one longword from a0 to a1, checks if the copied value is negative; if not and a global flag is set it clears that flag, otherwise writes a different sentinel.
- `frag_bsr_addi_3`: Short code fragment that calls another routine, then adds an address to d0.
- `frag_bsr_addi_4`: Short code fragment that calls another routine, then adds an address to d0.
- `frag_movea_move_rts_2`: Short code fragment that copies the memory at a2 (advancing a2) to a3, then copies d0 to the memory at a3, then copies the memory at an offset from a2 to a3, then copies d0 to the memory at a3, then copies the memory at an offset from a2 to a3, then copies d0 to the memory at a3, then returns.
- `build_dual_sprite_display_list`: Copies a header longword, then for each of two sprite descriptors reads an offset word, adds it to a global base pointer, and writes two 16-bit words plus one 32-bit longword per iteration from the resolved source into the output list.
- `blit_scroll_entries_with_flush`: Reads a global index, selects a 16-byte entry from a table by shifting the index left by 4, then loops while the first word is nonzero, reading two words and a pointer from a second table, calling a blit routine followed by a flush routine each iteration.
- `blit_four_rectangles_via_copper`: Loops four times, each iteration waiting for blitter idle, clearing BLTAMOD and BLTDMOD, setting BLTCON0 to 2544 and BLTCON1 to 0, loading source and destination pointers from a0 and a1 into BLTAPTH and BLTDPTH, then triggering the blit with BLTSIZE set to 16404.
- `load_resources_for_scene_entry`: Increments a global scene counter, checks a flag at offset 2346 to choose between two tables of filenames; loads two filename pointers and their destination addresses, calls the file-loading routine for each, then calls two additional initialization subroutines.
- `apply_bitmask_to_bitmap_buffer`: Loops over a bitmap buffer starting at offset 81920 from a global address, testing individual bits across five planes spaced 20480 bytes apart; where all five bits are clear it ORs a mask byte into the output buffer, otherwise it ANDs the complement of that mask.
- `clears_table_and_populates_entries`: Clears a block of longwords at the pointer stored in a global variable (counted by 4573 iterations), then iterates over a linked list of ten-word structures starting at offset 32 from a base address indexed through a global pointer table.
- `scroll_display_with_raster_sync`: Reads VPOSR to wait until the beam is between raster lines 50 and 100 (values 12800 to 25600), then adjusts a byte counter with carry propagation, compares against a threshold, and if valid writes four copper-move entries spaced by 20480 into chip memory before calling a scheduling routine.
- `frag_move_dbra_rts_11`: Short code fragment that copies d0 to the stack, then copies 255 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `patches_coplist_and_waits_raster`: Calls another routine, then copies a longword from four bytes before a global pointer into that pointer's target location.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `wait_for_raster_line_7`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_8`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_9`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `schedules_coplist_at_computed_raster`: Compares a global timer value plus 1760 against another global threshold; if below, it calls a short delay routine.
- `runs_blitter_fill_operations`: Loops four times, each iteration calling another routine to set up source pointers in a0 and a1, then writes those pointers to BLTAPTH and BLTDPTH respectively.
- `frag_movem_lea_bra_61`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_movem_lea_bra_62`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `blit_copper_scroll_region`: Computes source and destination addresses for up to four copper-style blits, adjusting them by scroll offsets derived from bit-plane width in a parameter structure passed via a0, then waits for the vertical blank bit in DMACONR before writing BLTCON0, BLTAPTH/BPTH/CPTH/DPTH, BLTA/B/C/DMOD, and BLTSIZE registers to perform each blit, and finally clears DMA enable by writing to DMACON.
- `scroll_playfield_via_blitter`: Computes a vertical scroll offset from a word at the pointer in a global variable, waits until VPOSR beam position matches the target line, then loops four times calling another routine to set up blitter registers (BLTAPTH, BLTDPTH, BLTAMOD, BLTDMOD, BLTSIZE) and trigger DMA with DMACON value 33792.
- `load_files_and_relocate_pointers`: Stores a global base address plus 4 into another global, then loops 11 times loading files from paired filename and destination tables via the file-loading routine; after an intermediate call it loads one more file, then adds the base address to each of 18 entries in three separate pointer tables and 29 entries in a fourth table.
- `initialize_audio_channel_descriptors`: Disables DMA via DMACON, then loops three times over a table of pointers at a global address, writing a handler address at offset 0, value 10 at offset 4, value 64 at offset 8, and a timer value computed by dividing an address by a word at offset 32 of a structure pointed to by another global.
- `update_audio_channel_from_event`: Reads a round-robin index from a global variable, increments it modulo four, computes an interrupt bit, and writes it to INTREQ.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (cmpa.l) and then falls through into the code that follows, with no return of its own.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `load_flipper_ingame_segment`: Sets DMACON to 32, opens dos.library using a filename referencing "FLIPPER:INGAME", then calls a library function at offset -150 with the segment data as argument and stores the result.
- `load_flipper_score_final_segment`: Loads a segment identified by the string "FLIPPER:PM-SCOREFINAL" via the DOS library, stores the returned segment handle in a global variable, then computes a pointer from it (handle times four plus four) and stores that pointer in another global.
- `frag_move_btst_bne_jmp_4`: Short code fragment that copies 15 to a fixed memory address, then tests bit 10 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_btst_bne_jmp_5`: Short code fragment that copies 240 to a fixed memory address, then tests bit 10 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_btst_bne_jmp_6`: Short code fragment that copies 3840 to a fixed memory address, then tests bit 10 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_bra_2`: Short code fragment that calls another routine (5 times in a row), then jumps to another point in the code.
- `process_input_and_update_scrolling`: Reads a global input byte into d7, clears a 32-bit counter at offset 74 of a state structure, then conditionally adjusts two scroll-offset fields (at offsets 0 and 6 of the structure) by stepping them in range zero to eight with wraparound, calling a blitter routine when each reaches four.
- `decrement_counter_and_copy_table`: Decrements a word counter at a fixed memory location; if it reaches zero, calls another routine, then writes five words (values 0, 56, 208, 11393, 11457) into a structure at offset 42 of a global pointer.
- `wait_for_raster_line_10`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `compare_byte_arrays_and_update`: Checks a global word at a fixed address and returns immediately if nonzero; otherwise selects source, destination, and count pointers from globals (with the count being 3 or 5 depending on a global flag), then loops that many times comparing bytes between two arrays via cmpm.b, calling another routine when they differ, incrementing a counter in d7 by 4 and advancing a pointer in a2 each iteration.
- `tick_counter_trigger_blit`: Increments a frame counter at offset -1 from a6, resetting it every 20 ticks; on odd ticks reloads a countdown byte at a2 with 4 and decrements it otherwise.
- `copy_sprite_data_from_table`: Reads an index from a global variable, multiplies it by 36 to offset into a static table, then copies the first longword to one global address and the second to another.
- `bcd_decrement_linked_list_entry`: Decrements a BCD value at a table entry using two successive abcd operations after writing 256 as a word, then compares the result against a global word and if equal copies three longwords from a source pointer to a destination buffer via a linked-list copy loop that wraps around.
- `advance_linked_list_write_cursor`: Increments a global counter at offset 120 in a table; if the counter exceeds 10, resets it to 1 and copies three longwords (a global value, a pointer from a1 decremented by 12, and an entry from a sub-table indexed by another global offset) into a circular buffer at a fixed address, wrapping the write cursor back to a fixed address on overflow.
- `copy_linked_list_entries_forward`: Copies a longword from the source pointer in a1 to the destination in a2, incrementing a2.
- `add_packed_bcd_to_accumulator`: Loads a longword from d0 into a buffer, then performs three abcd operations adding bytes of that buffer downward into a multi-byte BCD accumulator starting at a fixed address.
- `frag_move_andi_lsl_lsr_rts_2`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then masks d0 with 15, then shifts d0 left by 1, then copies d0 to the memory at a1 (advancing a1), then copies the memory at a0 to d0, then masks d0 with 240, then shifts d0 right by 3, then copies d0 to the memory at a1 (advancing a1), then returns.
- `check_scroll_bounds_advance`: Reads a global pointer and compares it against an end pointer; if they differ, dereferences two levels of indirection and checks whether a field at offset 4 in the result exceeds 299 decimal.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_6`: Short code fragment that jumps to another point in the code.
