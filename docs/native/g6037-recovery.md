# Game 6037 (arctic fox (1986)(electronic arts)[o]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06037). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (924240 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 192 of 192 named (0 author symbols), 192 of 192 described (84 by rule, 55 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 186 of 186 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6656 bytes, 17 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2356 of 2356 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3471 |
| code | 13552 |
| data | 769975 |
| padding | 26 |
| unused | 137216 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Arctic Fox (1986)(Electronic Arts)[o].adf:bootblock | 1 | 50 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2130 | 173 |
| Arctic Fox (1986)(Electronic Arts)[o].adf bytes 884224-887296 (code never loaded by a reference run) | 1 | 25 | 2 |
| Arctic Fox (1986)(Electronic Arts)[o].adf bytes 889856-890368 (code never loaded by a reference run) | 1 | 25 | 4 |
| Arctic Fox (1986)(Electronic Arts)[o].adf bytes 890880-891392 (code never loaded by a reference run) | 1 | 0 | 0 |
| Arctic Fox (1986)(Electronic Arts)[o].adf bytes 893440-893952 (code never loaded by a reference run) | 1 | 59 | 6 |
| Arctic Fox (1986)(Electronic Arts)[o].adf bytes 894976-896000 (code never loaded by a reference run) | 1 | 53 | 3 |
| Arctic Fox (1986)(Electronic Arts)[o].adf bytes 898560-899584 (code never loaded by a reference run) | 1 | 14 | 2 |

## Cases handled

- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: file .info (header 16 bytes, blocks hold 0): its blocks are judged as raw blocks outside the filesystem
- runtime segment an address: 186 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: bytes 884224-887296 look like code no run loaded: recovered position-independently (load address unknown)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: bytes 889856-890368 look like code no run loaded: recovered position-independently (load address unknown)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: bytes 890880-891392 look like code no run loaded: recovered position-independently (load address unknown)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: bytes 893440-893952 look like code no run loaded: recovered position-independently (load address unknown)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: bytes 894976-896000 look like code no run loaded: recovered position-independently (load address unknown)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: bytes 898560-899584 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: 6 logged loads cover 6656 bytes of the image
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: 17 track-loaded blocks found in recovered runtime segments and classified through them
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.70)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 22-277 (bytes 11264-142336) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.81)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 282-308 (bytes 144384-158208) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.35)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 312-343 (bytes 159744-176128) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.12)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 346-351 (bytes 177152-180224) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.35)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 353-355 (bytes 180736-182272) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.09)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 362-366 (bytes 185344-187904) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.24)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 369-370 (bytes 188928-189952) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.91)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 378-382 (bytes 193536-196096) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.03)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 384-386 (bytes 196608-198144) outside the filesystem hold data, not code (opcode density 0.001, entropy 0.48)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 393-398 (bytes 201216-204288) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.69)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 400-402 (bytes 204800-206336) outside the filesystem hold data, not code (opcode density 0.001, entropy 0.91)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 409-413 (bytes 209408-211968) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.05)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 415-417 (bytes 212480-214016) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.24)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 422-435 (bytes 216064-223232) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.60)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 440-447 (bytes 225280-229376) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.26)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 449-458 (bytes 229888-235008) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.03)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 470-879 (bytes 240640-450560) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.98)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 882-1143 (bytes 451584-585728) outside the filesystem hold data, not code (opcode density 0.019, entropy 6.54)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 1146-1150 (bytes 586752-589312) outside the filesystem hold data, not code (opcode density 0.019, entropy 2.08)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 1152-1210 (bytes 589824-620032) outside the filesystem hold data, not code (opcode density 0.017, entropy 4.37)
- arctic fox (1986)(electronic arts)[o]/Arctic Fox (1986)(Electronic Arts)[o].adf: blocks 1212-1543 (bytes 620544-790528) outside the filesystem hold data, not code (opcode density 0.022, entropy 5.34)
- 3 never-loaded region(s), 4608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Arctic Fox (1986)(Electronic Arts)[o].adf:bootblock

- `allocate_and_load_boot_program`: Allocates a 4608-byte memory block via ExecAllocEntry, fills in fields of the passed structure (type set to 2 at offset 28, segment size at offset 36, data pointer at offset 40, bss size at offset 44), then calls a helper routine three times with values 96, 2048, and 3855 as arguments.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `read_secs`: Sets the request's address field to the given value with its lowest bit cleared, sets the command word to 2, stores the sector number shifted left by 9 bits as the offset and the count shifted left by 9 bits as the length, clears a flag byte, and runs the request synchronously.
- `write_secs`: Sets the request's address field to the given value with its lowest bit cleared, sets the command word to 3, stores the sector number shifted left by 9 bits as the offset and the count shifted left by 9 bits as the length, clears a flag byte, and runs the request synchronously.
- `allocate_memory_block_from_parameters`: Reads four parameters from the stack frame: an address (masked to even), two sizes shifted left by 9, and another value.
- `frag_move_moveq_jsr_tst_beq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then loads 11 into d1, then calls another routine, then tests d1, then branches if the last result was zero, then loads 2 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_jsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `update_td`: Zeroes the address, offset and length fields of the request passed in, sets the command word to 4, clears a flag byte, and runs the request synchronously.
- `motor_off`: Clears the address, offset and length fields of the request, sets its command to 9, and runs it synchronously.
- `disk_status`: Clears the address, offset and length fields of the request, sets its command from the second argument, runs it synchronously and returns the request's result field.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `get_scaled_index`: Multiplies a value from the stack by 4, adds it to a pointer from a global variable, and if the resulting address is not null, retrieves a longword from that address, increments it, and returns the new value scaled by 4; otherwise it returns 0.
- `look_up_table_entry_size`: Takes an index from the stack frame, multiplies it by 4, and uses it as an offset into a global pointer table.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_block_and_initialise`: A 47-instruction routine that calls the memory allocation function and two unnamed routines.
- `copy_and_refill_buffer`: Copies bytes from a source pointer to a destination pointer while decrementing a counter, and if the source pointer reaches the end pointer, it calls a routine to read 512 bytes into the buffer and updates the end pointer.
- `xor_buffered_data`: Calls a routine to prepare a stack frame, then if a global variable is non-zero, calls another routine and performs a bitwise XOR between its return value and the longword at the pointer stored in a6 plus 12 or 8 or 4 or 0 or whatever offset is appropriate, then returns.
- `load_hunk_file_segments`: Opens a file by calling a routine with AmigaDOS action code 1005 (open), allocates two memory buffers of 128 and 512 bytes, then enters a loop reading 4-byte hunk headers from the file and dispatching on their type codes (999 through 1010) to process each segment.
- `allocate_buffers_process_hunks`: Allocates two memory buffers (128 bytes and 512 bytes) via a sub-allocation routine, then reads hunk data from a file using a segment-loading helper.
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
- `frag_move_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_2`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_addq_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 1 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_addq_bsr_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 1 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_addq_bsr_bra_3`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 1 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_3`: Short code fragment that copies the memory at an offset from a6 to the stack (2 times in a row), then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_4`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_5`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_6`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_7`: Short code fragment that copies the memory at an offset from a6 to the stack (2 times in a row), then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_8`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_moveq_move_jsr_addq_bra`: Short code fragment that loads 1 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_tst_beq_move_bsr_addq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `manage_buffer_lifecycle`: Calls another routine, stores a word from a global variable through a pointer at offset -40 of the frame, reads a longword from a global pointer into offset -36, then calls an allocation routine twice with sizes 512 and 128.
- `process_buffered_data`: Calls another routine with a pointer from a structure, then calls another routine using a value from the stack that has been shifted left by two bits and the original pointer.
- `process_buffered_data_2`: Calls another routine with a pointer from a structure, then calls another routine using a value from the stack that has been shifted left by two bits and the original pointer.
- `read_and_decrypt_file_blocks`: Calls a routine to process a block, reads a specified number of bytes from a file into a buffer, and then enters a loop that calls a routine to update table pointers and XORs the resulting value into each word of the buffer.
- `read_and_decrypt_file_blocks_2`: Calls a routine to process a block, reads a specified number of bytes from a file into a buffer, and then enters a loop that calls a routine to update table pointers and XORs the resulting value into each word of the buffer.
- `frag_link_pea_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then pushes the address of the memory at an offset from a6 onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `update_table_pointers_and_xor`: Calls another routine with a pointer to a local variable, then enters a loop that calls two other routines to compute offsets and a third to get a base address.
- `iterate_and_call_scaled_routine`: Calls another routine with a pointer to a local variable in a loop; while the result is nonzero it increments that value by one, shifts it left by two, pushes both the shifted value and the original argument onto the stack, calls another routine, then re-fetches the loop variable and repeats.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `iterate_and_call_scaled_routine_b`: Identical in structure to R2: loops calling another routine with a pointer to a local variable, and while the result is nonzero increments it by one, shifts left by two, pushes both values onto the stack, calls another routine, then re-fetches the loop variable and branches back.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then calls another routine, then removes the stack frame held in a6, then returns.
- `loop_buffer_processing`: Calls another routine, then enters a loop that calls another routine with a shifted pointer, and calls another routine multiple times before checking a value and returning.
- `process_buffered_data_3`: Calls another routine with a pointer from a structure, then calls another routine using a value from the stack that has been shifted left by two bits and the original pointer.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `iterate_and_call_shifted_index`: Loops calling another routine with a pointer to a local variable; while the result is nonzero it re-fetches the same local variable, shifts it left by two, pushes both the shifted value and the original argument onto the stack, calls another routine, then branches back to re-test the loop condition.
- `frag_pea_move_bsr_addq_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `execute_fixed_calls`: Calls a routine with the constant eight, calls another routine using a value from the stack, and then calls a third routine using that same stack value shifted left by two bits.
- `allocate_and_initialize_buffer`: Calls another routine, calculates a size, calls a routine to allocate memory, updates a global pointer with an even-aligned address, and then calls another routine to fill a portion of that memory.
- `update_structure_fields`: Calls another routine to retrieve a pointer, then updates four fields in a structure: it sets a field at offset 8 with a value from the stack, sets a field at offset 12 with an incremented global pointer, sets a field at offset 16 with a bit-shifted global value, and sets a field at offset 20 with a value loaded from a table.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_tst_bgt_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests the memory at an offset from a6, then branches if the comparison was greater, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `copy_block_and_refill_buffer`: Compares a 32-bit value at offset 8 of a6 against 128 and branches if it is less than or equal; otherwise pushes the constant 128, a pointer loaded from a global address, and the value at offset 12 of a6 onto the stack, calls another routine, adjusts the stack, subtracts 128 from the value at offset 8 of a6, and branches back to re-test.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then copies a fixed memory address to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `allocate_buffer_and_fill_entries`: Computes a byte count as (argument at offset 12 plus 2) times 4 and stores it in a global variable.
- `decode_and_fill_buffer_entries`: Stores a shifted argument into a global variable, then loops while an index is less than or equal to a limit.
- `decrement_and_return`: Decrements a value loaded from a stack offset and returns it.
- `call_scaled_function_pointer`: Reads a value from offset 4 of the stack, adds one, shifts it left by two to compute a byte address, loads that address as a code pointer, saves registers d1 through d7 and a2 through a6 on the stack, jumps to the computed routine via that pointer, then restores all saved registers and returns.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies d3 to the stack, then copies d2 to the stack, then copies d1 to the stack, then calls another routine, then adds 12 to a7, then copies d0 to d1, then restores saved registers from the stack, then returns.
- `frag_movem_move_sub_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies d3 to the stack, then subtracts a fixed memory address from d2, then copies d2 to the stack, then copies d1 to the stack, then calls another routine, then adds 12 to a7, then copies d0 to d1, then restores saved registers from the stack, then returns.
- `setup_data_structure_with_pointers`: Stores the constant 268 at offset -4 of a6, loads it into a0, writes two fixed addresses (from globals) into offsets 0 and 4 of the structure pointed to by a0, clears offset 8 to zero, then removes the stack frame and returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (add.b, muls.w) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `merge_and_update_tables`: Adds a longword from one table to another, updates the two table pointers by adjusting them based on a boundary check, and returns the longword at the updated first pointer.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (bclr.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `dispatch_command_by_opcode_value`: Clears a global variable and offset -4 of the frame, then compares the value at offset 12 of the frame against 1005 and 1006.
- `initialize_entry_and_allocate_block`: Pushes the pointer at offset 8 of the frame and a global value onto the stack, then calls another routine.
- `initialize_file_structure_entry`: Calls a routine with the pointer at offset 8 of the frame and a global value, then allocates a 44-byte block via another allocation routine.
- `allocate_and_initialize_structure_a`: Calls another routine with a size argument, stores the result at offset 28 of the structure in a6, writes the constant 1006 at offset 20, clears offset 12, then calls an allocation routine requesting 2048 bytes with flags 65538.
- `frag_bsr_tst_beq_moveq_move_unlk_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to a fixed memory address, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `initialize_entry_and_allocate_buffers`: Pushes the pointer at offset 8 of the frame and a global value onto the stack, then calls another routine.
- `allocate_and_initialize_structure_b`: Calls an allocation routine twice: first for 44 bytes with flags 65538, then for 2048 bytes with the same flags.
- `frag_moveq_move_unlk_rts`: Short code fragment that loads 5 into d0, then copies d0 to a fixed memory address, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `initialize_data_structure`: Clears a 32-bit value at a location pointed to by a value on the stack and writes the constant a fixed address to an offset of 40 from that same location.
- `dispatch_on_structure_type_field`: Clears a global status variable, then reads the longword at offset 20 of the structure pointed to by a6+8.
- `write_sector_and_update_metadata`: Computes a sector count by adding 511 to the first field of the structure at offset 8 of a6 and shifting right by 9, then calls an allocation routine with that value.
- `copy_buffer_and_write_sectors`: Copies the value at offset 16 of the structure pointed to by a6+8 into a local variable, calls a subroutine with no arguments, then pushes 2048 and the value at offset 28 of that structure onto the stack and calls another routine.
- `frag_moveq_move_unlk_rts_2`: Short code fragment that loads 5 into d0, then copies d0 to a fixed memory address, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `copy_and_process_data`: Copies data from one buffer to another while updating counters and handles boundary conditions, returning the total bytes processed.
- `write_bytes_through_buffer`: Checks whether the first field of the structure at a6+8 is zero; if so, it computes a sector-aligned byte count by shifting the size parameter right by 9 and back left by 9.
- `copy_buffer_bytes`: Loops through a source buffer to copy bytes to a destination, calls a flush routine if a specific condition is met, and increments several counters in a structure and a global variable.
- `frag_link_movea_move_cmpi_beq_moveq_unl`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to the memory at an offset from a6, then compares the memory at an offset from a0 with 1005, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `dispatch_on_command_value`: Loads the long at offset 16 of a6 into d0 and compares it against 1; if equal, it branches forward.
- `frag_move_movea_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a0, then adds d0 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_add_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at a0, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `update_minimum_value`: Compares a value at offset 12 of a structure with a value at offset 0 of the same structure, and if the value at offset 12 is smaller, stores it at offset 0.
- `mfill_buf`: Computes a sector number from the file position shifted right by nine bits plus a base value, reads four sectors into the 2048-byte buffer with a read call, then sets the read pointer to the buffer start plus the position's low nine bits and sets the buffer end 2048 bytes past the start.
- `frag_link_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then compares a0 with the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `flush_buffer_and_advance_pointers`: Computes the number of bytes between two fields (offsets 24 and 28) of the structure at a6+8, subtracts that from the first field to get a byte count, shifts right by 9 for a sector count, and adds the value at offset 4 to form a starting sector address.
- `mfdrive`: Copies the first stack argument into a global variable as a longword and returns zero in d0.
- `open_device_and_allocate_buffer`: Reads a global variable at offset 48; if it is not -1, uses it as an argument.
- `open_device_and_allocate_buffers`: Pushes flags a fixed address and size 56 onto the stack, calls an allocation routine, and stores the result in a global variable.
- `frag_move_jsr_addq_tst_bne_moveq_unlk_r`: Short code fragment that copies 65538 to the stack, then copies 1024 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then tests d0, then branches if the last result was not zero, then loads 6 into d0, then removes the stack frame held in a6, then returns.
- `frag_moveq_move_jsr_lea_unlk_rts`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then copies a fixed memory address to the stack, then loads 22 into d0, then copies d0 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `mflush_dir`: Calls a write routine to store two sectors from the global directory table buffer to sector 22 of the device.
- `frag_tst_beq_move_jsr_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_tst_bne_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 1 into d0, then returns.
- `close_directory_and_free`: Calls four different routines using a pointer from a global variable, then frees a memory block of size 1024 at the address stored in a global variable and sets that global variable to zero.
- `find_entry_by_string_match`: Calls another routine with the pointer at offset 12 of the frame, then loops from index 0 up to 38.
- `search_entries_with_comparison`: Calls another routine with a count of 26, then computes an address by adding offset 8 of the frame plus 28 plus the current index.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `find_free_slot_and_copy_name`: Calls a subroutine with the string parameter from offset 12 of a6, then iterates over table entries indexed by a counter from 0 to 37.
- `frag_addq_bra_2`: Short code fragment that adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `toupper`: Walks a null-terminated string at the pointer argument, replacing each byte in the range 97 to 122 with its value minus 32 in place, and stops at the terminating zero byte.
- `compare_two_strings_bytewise`: Clears an index at offset -4 of the frame, then loops: adds the index to the pointers at offsets 8 and 12 of the frame and reads a byte from each.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `compare_bytes_at_indexed_offsets_2`: Loads a signed offset from offset -4 of the frame in a6, adds it to the pointer at offset 8 and to the pointer at offset 12 to form two addresses.
- `compare_bytes_at_offsets`: Loads a long from offset negative 4 of a6, adds it to both the structure pointer at a6+8 and the pointer at offset 12 of a6 to form two addresses.
- `frag_addq_bra_3`: Short code fragment that adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `strcopy`: Copies a null-terminated string from a source to a destination and returns the number of bytes copied.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (addi.l) and then falls through into the code that follows, with no return of its own.
- `initialize_file_struct_and_query_size`: Clears eight longwords of the structure pointed to by a5 (offset 12 of a6), storing the file handle from offset 8 and the size parameter from offset 16 into fields at offsets 4 and 8.
- `seek_file_position_twice`: Calls a routine with arguments 1, 0, and the file handle in d7 to seek, then calls the same routine again with arguments 0, 0, and the same handle.
- `seek_file_position`: Calls a routine, compares a value at offset 16 of a structure in a5 to 8, and if it is smaller, stores negative four in a local variable before returning it.
- `open_rgroup`: Copies several longword fields from one structure into a second structure, computes a new field from the difference of two source fields plus another field, clears the remaining fields, and returns a negative error code if that value exceeds a limit or is odd.
- `close_rgroup`: If the first longword of the structure passed in is nonzero, adds the difference between a field at offset 12 of the structure and the value at offset 12 of the referenced structure to the field at offset 32, copies the new value to offset 12, and returns zero.
- `seek_within_file_by_amount`: Initializes a local result to zero and checks whether the parameter at offset 12 of a6 is positive; if not, it skips ahead.
- `frag_move_movea_add_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a0, then adds d0 to the memory at an offset from a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `seek_file_and_advance_chunk_header`: Computes a byte count as the difference between fields at offsets 24 and 32 of the structure in a5, adds 1 if bit 0 of offset 24 is set, then calls a seek routine with that count.
- `initialize_state_and_compute_delta`: Stores -9 at offset 20 of the structure in a5, clears offsets 28 and 32 to zero, then computes the difference between the longwords at offsets 16 and 12 and stores it at offset -12 from a6.
- `frag_move_cmpi_bge_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 8, then branches if the comparison was greater or equal, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `read_chunk_header_and_validate_tag`: Reads 8 bytes from offset 20 of the structure in a5 into a local buffer via a file read routine using the handle at offset 8.
- `frag_moveq_move_movem_unlk_rts`: Short code fragment that loads 247 into d0, then copies d0 to the memory at an offset from a5, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `validate_chunk_type_tag`: Checks whether the 32-bit tag at offset 20 of the structure pointed to by a5 matches one of three known four-character type identifiers; if it does not match any, stores -4 into that offset and returns -4.
- `frag_addq_subq_tst_bgt_moveq_move_bra`: Short code fragment that adds 8 to the memory at an offset from a5, then subtracts 8 from the memory at an offset from a6, then tests the memory at an offset from a5, then branches if the comparison was greater, then loads 247 into d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `clamp_remaining_value_to_delta`: Tests the longword at offset 24 of a5; if negative it branches forward.
- `frag_move_moveq_subi_bmi_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a5 to d0, then loads 32 into d1, then subtracts 8 from d1, then branches if the last result was negative, then compares d0 with a location in the code, then branches if the last result was not zero, then jumps to another point in the code.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_movem_moveq_tst_bpl_bra`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then loads 0 into d7, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 250 into d7, then jumps to another point in the code.
- `frag_movea_move_sub_cmp_ble_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a0 from d0, then copies the memory at an offset from a6 to d1, then compares d1 with d0, then branches if the comparison was less or equal, then loads 248 into d7, then jumps to another point in the code.
- `copy_data_via_buffer_handler`: Tests the longword at offset 16 from a6; if non-positive it branches to exit.
- `frag_moveq_bra`: Short code fragment that loads 247 into d7, then jumps to another point in the code.
- `frag_move_movea_add_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a0, then adds d0 to the memory at an offset from a0 (2 times in a row), then copies d7 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `dispatch_chunk_by_fourcc_type`: Calls a routine to initialize a file structure from offset 8 of the frame, then reads a four-character chunk type.
- `frag_movea_pea_jsr_addq_move_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at a1 to a0, then pushes the address of the memory at an offset from a6 onto the stack, then calls the routine whose address is in a0, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `execute_and_clamp_result`: Loads a pointer from offset 12 of the structure in a6, then loads a function address from offset 12 of that nested structure and calls it with a stack parameter at offset -40 from a6.
- `open_resource_group_by_name`: Links a stack frame, stores 1 as a word at offset -42 from a6, pushes a pointer to the stack buffer at offset -36 and the value at offset 8 of the frame onto the stack, then calls another routine with those two arguments.
- `frag_movea_cmpi_bne_clr_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then compares the memory at an offset from a0 with an address, then branches if the last result was not zero, then clears the memory at an offset from a6, then jumps to another point in the code.
- `iterate_chunk_types_matching`: Stores a pointer from offset 12 of the frame into offset -32, then calls another routine to read a longword.
- `process_chunk_with_dispatch_loop`: Compares a longword at offset -16 of the frame against the value a fixed address.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_clr_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `get_fchunk_hdr`: Calls the chunk-header reader on its argument and, when the returned longword equals the constant a fixed address, stores the value negative 9 into offset 20 of the structure and returns that value.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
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

### Arctic Fox (1986)(Electronic Arts)[o].adf bytes 884224-887296 (code never loaded by a reference run)

- `execute_infinite_processing_loop`: Stores the input d0 ORed with 253 into a stack-based array, saves the ExecBase address into a global variable, then stores the address of that stack array into another global.
- `frag_movem_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### Arctic Fox (1986)(Electronic Arts)[o].adf bytes 889856-890368 (code never loaded by a reference run)

- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `decrement_and_return_2`: Decrements a value loaded from a stack offset and returns it.
- `frag_movem_move_jsr_adda_rts_2`: Short code fragment that saves registers on the stack, then copies d3 to the stack, then copies d2 to the stack, then copies d1 to the stack, then calls another routine, then adds 12 to a7, then copies d0 to d1, then restores saved registers from the stack, then returns.
- `frag_movem_move_sub_jsr_adda_rts_2`: Short code fragment that saves registers on the stack, then copies d3 to the stack, then subtracts a fixed memory address from d2, then copies d2 to the stack, then copies d1 to the stack, then calls another routine, then adds 12 to a7, then copies d0 to d1, then restores saved registers from the stack, then returns.

### Arctic Fox (1986)(Electronic Arts)[o].adf bytes 893440-893952 (code never loaded by a reference run)

- `compare_indexed_bytes_loop`: Reads an index from offset -4 of the frame and adds it to the pointers at offsets 8 and 12 to compare bytes in a loop.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `compare_indexed_bytes`: Loads a signed offset from offset -4 of the frame in a6, adds it to the pointers at offsets 8 and 12, compares the byte at each resulting address, and returns one if the second is greater or zero.
- `compare_bytes_at_indexed_offsets`: Loads a signed offset from offset -4 of the frame in a6, adds it to the pointer at offset 8 and to the pointer at offset 12 to form two addresses.
- `frag_addq_bra_4`: Short code fragment that adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `strcopy_2`: Copies a null-terminated string from a source to a destination and returns the number of bytes copied.

### Arctic Fox (1986)(Electronic Arts)[o].adf bytes 894976-896000 (code never loaded by a reference run)

- `initialize_file_struct`: Zeroes fields of a structure pointed to by a5, stores a count and a pointer into it, then returns minus five if the count is not positive; otherwise branches onward.
- `seek_file_and_store_result`: Calls a file routine twice with different arguments (first mode 1, then mode 0), storing the second call's result at offset 16 of the structure in a5.
- `seek_file_position_2`: Calls a routine, compares a value at offset 16 of a structure in a5 to 8, and if it is smaller, stores negative four in a local variable before returning it.

### Arctic Fox (1986)(Electronic Arts)[o].adf bytes 898560-899584 (code never loaded by a reference run)

- `call_library_vector_444_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_450_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
