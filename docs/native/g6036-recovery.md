# Game 6036 (archon (1986)(electronic arts)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06036). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915904 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 135 of 135 named (0 author symbols), 135 of 135 described (45 by rule, 37 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1906 of 1906 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 3584 bytes, 2 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3419 of 3419 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2140 |
| code | 21250 |
| data | 427068 |
| padding | 38 |
| unused | 465408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Archon (1986)(Electronic Arts).adf:bootblock | 1 | 50 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3344 | 131 |
| Archon (1986)(Electronic Arts).adf bytes 777728-780288 (code never loaded by a reference run) | 1 | 25 | 2 |
| Archon (1986)(Electronic Arts).adf bytes 783360-783872 (code never loaded by a reference run) | 1 | 0 | 0 |
| Archon (1986)(Electronic Arts).adf bytes 787968-788480 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- extended reference run ignored: it does not re-execute 951 of the 2494 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 1246) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 119751 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 119751 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 1869 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: bytes 777728-780288 look like code no run loaded: recovered position-independently (load address unknown)
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: bytes 783360-783872 look like code no run loaded: recovered position-independently (load address unknown)
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: bytes 787968-788480 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: 3 logged loads cover 3584 bytes of the image
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: 20 track-loaded blocks found in recovered runtime segments and classified through them
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: blocks 11-518 (bytes 5632-265728) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.57)
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: blocks 523-623 (bytes 267776-319488) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.70)
- archon (1986)(electronic arts)/Archon (1986)(Electronic Arts).adf: blocks 1534-1534 (bytes 785408-785920) outside the filesystem hold data, not code (opcode density 0.059, entropy 2.81)
- 3 never-loaded region(s), 3584 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 107520 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Archon (1986)(Electronic Arts).adf:bootblock

- `load_boot_block_into_memory`: Calls the Amiga Exec library at offset -204 from a6 to load a boot block of 9 sectors into memory, then populates fields in the structure pointed to by a1: sets type to 2 at offset 28, stores the sector count shifted left by 9 at offset 36, stores the destination address at offset 40, and stores another size value shifted left by 9 at offset 44.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movem_bsr_addq_jsr_bra`: Short code fragment that copies a fixed memory address to a fixed memory address, then saves registers on the stack, then copies a7 to a fixed memory address, then copies a0 to the stack, then copies 68 to the stack, then calls another routine, then adds 2 to a7, then calls another routine, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies a fixed memory address to a7, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `initialize_disk_and_load_data`: Sets up disk I/O by allocating a 56-byte request block and initializing it, then opens a file and reads its header to extract dimensions and data pointers.
- `scan_for_sentinel_value`: Advances a pointer by 2 bytes in a loop, comparing each word against the long constant an address until a match is found, then returns the address four bytes past that match in d0.
- `create_std_io`: Creates an unnamed message port through the port-creation routine and stores its address in the caller's structure.
- `delete_std_io`: Deletes the message port stored in the structure and frees the 56-byte block holding the structure.
- `read_secs`: Sets the request's address field to the given value with its lowest bit cleared, sets the command word to 2, stores the sector number shifted left by 9 bits as the offset and the count shifted left by 9 bits as the length, clears a flag byte, and runs the request synchronously.
- `write_secs`: Sets the request's address field to the given value with its lowest bit cleared, sets the command word to 3, stores the sector number shifted left by 9 bits as the offset and the count shifted left by 9 bits as the length, clears a flag byte, and runs the request synchronously.
- `initialize_structure_and_validate`: Stores an even-aligned pointer from parameter 16 into offset 40 of the structure at a1, writes 11 as a word at offset 28, shifts parameters 12 and 20 left by 9 bits into offsets 44 and 36 respectively, clears byte 30, then calls another routine with d0 from parameter 20 and 11 in d1; if the result is nonzero it returns 1, otherwise it falls through to return normally.
- `frag_move_moveq_jsr_tst_beq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then loads 11 into d1, then calls another routine, then tests d1, then branches if the last result was zero, then loads 2 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_jsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `update_td`: Zeroes the address, offset and length fields of the request passed in, sets the command word to 4, clears a flag byte, and runs the request synchronously.
- `motor_off`: Clears the address, offset and length fields of the request, sets its command to 9, and runs it synchronously.
- `disk_status`: Clears the address, offset and length fields of the request, sets its command from the second argument, runs it synchronously and returns the request's result field.
- `frag_movea_jsr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then calls the routine whose address is in a0, then returns.
- `configure_disk_drive_hardware`: Copies 20 bytes from a fixed table into a structure pointed to by the first argument, then masks bits in CIAA data direction register A with decimal 195 and sets both CIAB data direction and CIAB data registers to decimal 255.
- `recompute_control_port_byte`: Sets bit 7 in the CIA port B data register, then reads it back and clears bits using a mask derived from byte 1 of the argument structure shifted left by 7, and finally ANDs with the complement of byte 0 of the same structure before writing the result back to the port B register.
- `frag_link_move_ori_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to d0, then merges 120 into d0, then copies d0 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `countdown_and_call_helper`: Reads a long parameter from the stack, shifts it right arithmetically by 2, decrements it by 1 and stores it back; if the result is nonzero it calls another routine in a loop until the value reaches zero, otherwise it returns immediately.
- `check_flag_then_set_and_call`: Takes a pointer from its stack argument and tests the byte at offset 1; if nonzero, returns zero immediately.
- `set_control_bit0_and_delay`: Sets bit 0 of a control byte and runs a delay of 3000 counts.
- `seek_drive_and_wait_ready`: Calls a setup routine on the request block, clears a word at offset 6, then pulses bit 2 of the CIAA PRA register to step the drive.
- `step_drive_and_update_position`: Compares a target track value from the argument with the current word at offset 6 of the structure in a0, sets or clears bits 2 and 1 of CIAB_PRB to select direction when they differ, then steps the drive by calling a helper routine repeatedly for the absolute difference count, waits a delay of 15000 counts, stores the new track value back into offset 6, and calls another routine with the structure pointer.
- `setup_disk_command`: Initializes a disk command request block by setting up interrupt registers, storing a data pointer at offset 32 of the request block, and calling another routine to issue the command.
- `check_flag_and_process`: Takes a pointer to a request block at offset 8 on the stack, tests byte 1 of that block, and returns zero if it is already clear.
- `set_audio_control_registers`: Writes 32767 to the custom chip interrupt enable register, then writes the upper and lower 16-bit halves of parameter 1 (each ORed with 32768) to the interrupt enable and audio control registers respectively, and finally calls another routine with parameter 2 pushed on the stack.
- `search_bitfield_for_pattern`: Extracts a nibble and a word index from parameter 3, then iterates through words at a pointer in parameter 2, accumulating bits into d7 by shifting and adding successive words; after each accumulation it compares the upper 16 bits of d7 against the target value in parameter 1, returning the original parameter 3 on match or -1 if the word index exceeds the limit in parameter 4.
- `initialize_disk_operation`: Allocates a 56-byte I/O request block, configures it through several setup subroutines, then reads two disk sectors using command codes 37445 and 37450 with a timeout of 13000.
- `fetch_shifted_value`: Computes a word index by adding one to parameter 2, shifting right by 5, and adding parameter 3; extracts the remainder modulo 32 as a bit offset.
- `allocate_and_read_disk_sector`: Allocates a 56-byte block via a memory allocation call, initializes it as an I/O request structure by calling a setup routine, then allocates a second buffer of 512 bytes, multiplies a parameter from the argument at offset 12 by 11 using a multiply routine, submits a read command with sector number and buffer, waits for completion, frees the message port, and releases the second buffer before returning the result.
- `initialize_lookup_table`: Initializes a table with a constant value, then populates subsequent entries using a calculation based on the previous entry's value, and finally stores three pointers to different offsets within that table into global variables.
- `xor_and_update_tables`: Initializes a table with values from another source, performs bitwise XOR operations on elements of the table, and updates table pointers based on boundary checks.
- `allocate_xor_decrypt_buffer`: Allocates a 220-byte block via a memory allocation call, calls an initialization routine on it, then clamps a count parameter to a maximum of 55 and XORs each longword of the allocated buffer with corresponding data from the source pointer passed as the first argument.
- `xor_table_elements_in_place`: Loops from zero up to a count stored at offset 12 of the stack frame, XORing each long element of the table pointed to by offset 8 with the corresponding element of the table at offset -8, then calls another routine with the first table pointer and returns it.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies 220 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_move_asr_andi_unlk_rts`: Short code fragment that creates a stack frame in a6, then loads 16 into d0, then copies the memory at an offset from a6 to d1, then shifts d1 right by d0, then masks d1 with 255, then copies d1 to d0, then removes the stack frame held in a6, then returns.
- `process_task_data`: Calls another routine with zero to obtain a base pointer, then enters three sequential loops that XOR elements of a table at parameter 1 against results from repeated calls to another routine, using index ranges starting at 10 (up to 17), 10 (up to 15), and 32 (up to 48).
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (add.b, add.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `merge_and_update_tables`: Adds a longword from one table to another, updates the two table pointers by adjusting them based on a boundary check, and returns the longword at the updated first pointer.
- `frag_addi_moveq_link_move_clr_unlk_rts`: Short code fragment that adds 0 to the memory at a4 (advancing a4), then loads 38 into d6, then creates a stack frame in a6, then copies a fixed memory address to d0, then clears a fixed memory address, then removes the stack frame held in a6, then returns.
- `load_bitmap_fragment_file`: Checks whether the longword at offset 28 of the argument structure equals the four-character code for ILBM; if not, it returns zero immediately.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `parse_fragment_data_block`: Reads a 20-byte record from a file into a local buffer, extracting two words and one byte into global variables for width, height, and fragment count respectively, clamping the count to a maximum of 5.
- `frag_link_movea_move_cmpi_beq_moveq_unl_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then compares the memory at an offset from a0 with an address, then branches if the last result was zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_pea_move_jsr_addq_tst_beq_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `parse_map_and_header_chunks`: Calls a chunk-reading routine in a loop.
- `parse_file_header_fields`: Reads a byte at offset 17 of a structure pointed to by a global variable, writing a space character there, then calls a routine to copy 8 bytes from offset 38 into offset 17 of the same structure, checks if the result is negative, and if so calls another routine that compares against known four-character codes, setting a flag byte at offset 16 when a match is found and copying additional data.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `get_li_ilbm`: Copies 102 bytes from a source pointer found at offset 4 of the structure in a0 into a local stack buffer one byte at a time, then calls another routine with the structure and that buffer.
- `get_picture`: Stores the addresses of three image loader routines and one data reader routine into a stack table, copies four incoming arguments into global variables, calls the reader with the table and returns whether its result equals -2.
- `main0`: Opens the graphics library and on initialization loads a picture into a buffer, sets up a view, rastport and virtual port sized from global width and height, merges the copper list, loads 4-bit color registers and enables DMA; on teardown it disables DMA, restores the view, frees the copper resources and closes the library.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (bchg.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `handle_command_id`: Stores a pointer into a global variable, compares a value from a structure against two constants, and if the second constant matches, calls another routine and updates the global variable based on the result.
- `process_disk_buffer_command`: Clears a global status byte, then checks a command type at offset 20 of the parameter structure against two constants.
- `read_sequential_file_data`: Reads sequential data from a file by computing sector-aligned offsets, calling a read routine to fill a buffer, then copying bytes one at a time to an output buffer while updating position counters and checking for completion or buffer-refill conditions.
- `write_aligned_sectors_then_bytes`: If the byte at offset 0 of the structure pointed to by argument 1 is zero, computes the number of complete 512-byte sectors from the length in argument 3, calls a write routine with that sector count, a source pointer and an address field, then advances the stored byte count and adjusts the remaining length and buffer pointer.
- `copy_buffer_bytes`: Loops through a source buffer to copy bytes to a destination, calls a flush routine if a specific condition is met, and increments several counters in a structure and a global variable.
- `frag_link_movea_move_cmpi_beq_moveq_unl`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to the memory at an offset from a6, then compares the memory at an offset from a0 with 1005, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `mfill_buf`: Computes a sector number from the file position shifted right by nine bits plus a base value, reads four sectors into the 2048-byte buffer with a read call, then sets the read pointer to the buffer start plus the position's low nine bits and sets the buffer end 2048 bytes past the start.
- `frag_link_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then compares a0 with the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `mfdrive`: Copies the first stack argument into a global variable as a longword and returns zero in d0.
- `initialize_disk_io_driver`: Initializes disk I/O by checking whether a global device handle is already open, allocating a message port of 56 bytes, creating an IO request structure, allocating a 1024-byte buffer, and issuing a command to the trackdisk device; returns zero on success or an error code on failure.
- `mflush_dir`: Calls a write routine to store two sectors from the global directory table buffer to sector 22 of the device.
- `frag_tst_bne_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d0, then returns.
- `search_string_match`: Searches for a string match by iterating through a character buffer, calling a string comparison routine, and returning the index of the match or -1 if not found.
- `process_string_and_buffers`: Calls a routine, enters a loop that checks a value against 38, calls a library function, and if a condition is met, calls another routine and updates structure members using results from a library function.
- `toupper`: Walks a null-terminated string at the pointer argument, replacing each byte in the range 97 to 122 with its value minus 32 in place, and stops at the terminating zero byte.
- `compare_two_strings_lexicographically`: Compares two null-terminated strings byte by byte using signed comparison, returning zero if they are equal, one if the first string is greater, or negative one if the first string is less; loops until a difference is found or a null terminator is reached.
- `strcopy`: Copies a null-terminated string from a source to a destination and returns the number of bytes copied.
- `open_riff`: Writes zero and the parameters into the fields of a structure through a pointer argument, seeks the file handle to determine its length, and returns a negative error code when the handle is invalid, the seek fails, or the file is shorter than 8 bytes.
- `open_rgroup`: Copies several longword fields from one structure into a second structure, computes a new field from the difference of two source fields plus another field, clears the remaining fields, and returns a negative error code if that value exceeds a limit or is odd.
- `close_rgroup`: If the first longword of the structure passed in is nonzero, adds the difference between a field at offset 12 of the structure and the value at offset 12 of the referenced structure to the field at offset 32, copies the new value to offset 12, and returns zero.
- `skip_fwd`: When the requested byte count is positive, seeks the file handle at offset 8 of the structure by that count, and on failure returns a negative error code; on success it adds the count to the field at offset 12 and returns zero.
- `read_iff_chunk_header`: Reads an 8-byte IFF chunk header from the file, validates the fourcc against CAT, LIST, or FORM when at top level, and dispatches to a handler via a jump table based on the chunk type code.
- `update_data_pointer_in_structure`: Computes an address at offset 28 from the structure in a5, passes it along with a count of 4 and the structure pointer to another routine that reads bytes into a buffer; if the returned value is nonzero it stores that value at offset 20 of the structure, then returns the value now at offset 20.
- `frag_link_movem_moveq_tst_bpl_bra`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then loads 0 into d7, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 250 into d7, then jumps to another point in the code.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `read_iff`: Opens a RIFF stream, reads the chunk header, and if it equals one of three constants calls the handler whose pointer is stored at offset 0, 8 or 12 of the structure passed in.
- `open_resource_group_entry`: Stores the value 1 into a local word variable, pushes its address and a parameter from the caller's frame onto the stack, calls another routine to open or look up a resource group entry, stores the returned pointer in a local variable, and returns it.
- `frag_movea_cmpi_bne_clr_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then compares the memory at an offset from a0 with an address, then branches if the last result was not zero, then clears the memory at an offset from a6, then jumps to another point in the code.
- `dispatch_iff_chunk_handler`: Reads an IFF chunk header via a subroutine call and stores the result in d0.
- `handle_prop_command_response`: Compares a longword at offset negative 16 from a6 against a four-character code, clears a word at offset negative 42 if they differ, then checks whether a longword at offset negative 40 is zero and calls a routine to fetch a value into it; if the result is positive it overwrites it with negative 9, and if the result equals negative 1 it returns 0 instead.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_clr_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `get_fchunk_hdr`: Calls the chunk-header reader on its argument and, when the returned longword equals the constant a fixed address, stores the value negative 9 into offset 20 of the structure and returns that value.
- `dispatch_iff_chunk_with_save`: Creates a stack frame, saves d7 and a5, loads a pointer from offset 4 of the argument structure into a5, then calls a chunk-header reader.
- `store_d7_to_structure`: Stores the value of d7 into a field at offset 20 of a structure pointed to by a6.
- `dispatch_iff_chunk_simple`: Creates a stack frame, saves d7, then calls a chunk-header reader with the argument from offset 8.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `decode_compressed_data_block`: Decodes compressed data from a source buffer to a destination buffer by reading control bytes: non-negative bytes indicate literal runs copied directly, while negative bytes indicate repeated-byte sequences; it manages remaining input and output byte counters and stops when either is exhausted or an error condition occurs.
- `convert_binary_to_hex_string`: Reads binary data from a source structure by calling another routine to fetch 3 bytes at a time, then converts each group of three nibbles into a 16-bit word stored in the output buffer; it loops for a count determined by comparing a byte parameter against a computed limit.
- `process_fragment_collision_data`: Processes collision detection parameters from a structure at offset 20 of the frame, computing stride and total size values, then builds a local array of up to 17 pointers from a secondary structure at offset 12.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `create_port`: The routine allocates a signal bit and a memory block, initializes fields in the block with parameters and the current task pointer, and either initializes a message list or adds the port to a global list.
- `delete_port`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `call_library_vector_192`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_360_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_vector_540`: Library stub: loads a library base from a global variable and calls the library function at offset minus 540 of that base, returning its result to the caller.
- `call_library_vector_564`: Library stub: loads a library base from a global variable and calls the library function at offset minus 564 of that base, returning its result to the caller.
- `copy_memory_block`: Copies a block of bytes from source to destination.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.
- `multiply_signed_integers`: Multiplies two signed 32-bit integers using multiple 16-bit multiplication and addition steps to produce a result in d0; it handles sign conversion by negating operands when negative, performs partial products with mulu, and applies sign correction to the final result.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Archon (1986)(Electronic Arts).adf bytes 777728-780288 (code never loaded by a reference run)

- `infinite_loop_with_registers`: Stores the Amiga execution base address into a global variable, saves a stack pointer value into another global, then enters an infinite loop that repeatedly calls two routines without any conditional exit.
- `frag_movem_move_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
