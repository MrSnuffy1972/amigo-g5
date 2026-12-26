# Game 3566 (EvilDawn v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03566). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (779818 top-level bytes in 36 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 41 raw-word lines |
| Functions named and described | pass, 385 of 385 named (0 author symbols), 385 of 385 described (246 by rule, 101 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1236 of 1236 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 31296 bytes, 118 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4888 of 6040 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 304770 |
| code | 24296 |
| data | 450680 |
| padding | 72 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 1346 | 91 |
| B | 2 | 465 | 43 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 73 | 61 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 105 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 75 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 52 | 29 |
| SPACE (raw code file, load address unknown) | 1 | 3895 | 118 |

## Cases handled

- EvilDawn_v1.0/EvilDawn_v1.0.hdf: hard-disk image (AmigaDOS OFS, 832 blocks): its filesystem parses and all 27 files in it are byte-identical to the extracted tree EvilDawn_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 65 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 25 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- EvilDawn_v1.0/EvilDawn_v1.0_hdf/EvilDawn/data/SPACE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- `process_disk_operations` (game.slave): Handles disk-related operations including checking status registers, performing calculations with disk parameters, and managing interrupt settings before returning. Kind: disk hardware check. Pass path: DSKLEN and DSKPTH registers are validated to ensure proper disk hardware configuration.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `store_context_and_dispatch_callbacks`: Stores the pointer in a0 into a global variable and copies it to a5, then writes a fragment address into another global.
- `frag_suba_jmp`: Short code fragment that subtracts a4 from a4, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `return_a4_or_a3_minus`: Copies a4 into d0; if a4 is zero it copies a3 instead, then subtracts 8 from d0 and returns that value in d0.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_tst_movem_rte`: Short code fragment that tests a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `deep_copy_entry_table`: Reads a 16-bit entry count at offset 14 of the source structure in a0, allocates a new block of that size times 8 plus 16 bytes via an AmigaOS library call through a6, copies the entry count into the new block's offset 14, then loops over each 8-byte entry copying its pointer field and size field from the source to the destination.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `compare_structure_data`: Compares byte sequences from two memory locations and returns a pointer to the second location if they match, otherwise it returns immediately.
- `find_node_by_string`: The routine iterates through a linked list and returns a pointer to a node if a string stored within the node matches a provided input string.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `setup_object_pointers`: Initializes object pointers by copying data from input parameters and setting up structure offsets, then performs bit-wise operations and calls a library routine before returning.
- `copy_node_offsets_to_a3_fields`: Reads two pointers from offsets four and eight of the structure at a1; if non-null, copies the longword at offset four of each pointed node into offsets 50 and 54 of a3, then pops the return address.
- `check_collision_flags`: XORs a global state word with a value from a linked list node and checks for specific bit flags.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 8 to a7, then returns.
- `frag_move_beq_rts`: Short code fragment that copies a0 to d0, then branches if the last result was zero, then copies a1 to d0, then branches if the last result was zero, then copies the memory at an offset from a0 to the memory at an offset from a1, then returns.
- `compute_and_store_byte_logic`: Calls a function pointer from a global structure and combines its result with register values using bitwise logic.
- `process_disk_operations`: Handles disk-related operations including checking status registers, performing calculations with disk parameters, and managing interrupt settings before returning.
- `frag_moveq_not_ror_cmp_beq_lea_move_rts`: Short code fragment that loads 0 into d4, then inverts d0, then rotates d0 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies a fixed memory address to the memory at a1, then returns.
- `wait_for_vposr_change`: Compares a byte from a global variable with a byte from the custom chip vertical position register in a loop, then clears bit 5 of the CIAA control register A and returns.
- `compute_scaled_time_into_a2_offset`: Loads a pointer from pc-relative memory, multiplies its first longword by 1440, adds the second, scales by 60, adds the third divided by 50, stores the result at offset 198 of a2 and restores registers.
- `process_disk_command_from_structure`: Reads a byte index from offset 67 of a3 and clears a status byte at offset 31 of a1.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `manage_interrupt_flags`: Manages interrupt flags by clearing and setting bits in a structure, then recursively calls itself to process multiple iterations before returning.
- `toggle_flag_bit_and_increment_counter`: Reads a byte from offset 43 of a3, clears the corresponding bit in a global byte at offset 597, and if that bit was previously set it sets bit 1 of the byte at offset 40 of a3.
- `frag_move_bra`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_2`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `install_pc_relative_pointer_into_global`: Loads a pc-relative address into a3, stores that address into memory at a3 minus offset, then loads another pc-relative address into a3 and moves it into d1 before returning.
- `create_dos_packet_for_file_path`: Counts the length of a null-terminated string pointed to by a0 (if longer than 32 bytes), allocates memory for it via AllocMem, copies the string into the new block prefixed with its length byte.
- `initialize_expansion_structures`: Uses memory allocation and queueing functions to build descriptor structures, sets flags, and stores global pointers into RAM.
- `frag_lea_jsr_movea_jmp`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `initialize_dos_port_and_dispatch_messages`: Finds the current task via FindTask, builds a DOS message port structure on the stack with the name 'DOS\.
- `build_dos_message_port`: A 20-instruction routine whose address is taken via a PC-relative LEA after leading data words.
- `frag_bsr_move_lsr_bne_bra`: Short code fragment that calls another routine, then copies d7 to d0, then calls another routine, then copies d7 to d1, then copies the memory at an offset from a4 to d2, then calls another routine, then shifts d0 right by 2, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_move_moveq_bra`: Short code fragment that calls another routine, then copies d7 to d0, then calls another routine, then loads 255 into d0, then jumps to another point in the code.
- `allocate_file_and_open_handle`: Calls three sub-routines in sequence to prepare a path string and allocate memory, then checks if the returned pointer is null; if not, it tests whether the long at offset 28 of the structure is negative and branches away if so.
- `frag_move_bsr_moveq_not_bra`: Short code fragment that copies d7 to d0, then calls another routine, then loads 0 into d0, then loads 39 into d1, then inverts d1, then jumps to another point in the code.
- `process_message_port_entries`: Calls another routine to check a condition, compares a field at offset 12 of a structure pointed to by d7 against a5, then reads a length from the structure and allocates memory via a library call; if allocation succeeds it copies data in a loop, allocates a second buffer of size 264 bytes, and copies additional fields including a pointer and four longwords into it before branching back.
- `frag_movea_move_jsr_moveq_bra`: Short code fragment that copies d2 to a1, then copies the memory at a1 to d0, then calls another routine, then loads 0 into d0, then loads 103 into d1, then jumps to another point in the code.
- `allocate_buffer_and_check_result`: Calls three sub-routines in sequence: first passes d7 to one routine, then passes d7 and -2 to another, then passes d7 to a third.
- `frag_moveq_not_bra`: Short code fragment that loads 34 into d1, then inverts d1, then jumps to another point in the code.
- `copy_block_and_process_strings`: Calls a setup routine, then checks if d7 is zero and exits early if so.
- `push_and_call_with_stack_frame`: Pushes a zero longword onto the stack, sets up a0 and a1 from a7 and d7, calls a routine at offset 120 in a library dispatch table via jsr, pops the stack frame, then loads a byte from a PC-relative address into a location eight bytes past d7 and branches based on the result.
- `frag_bsr_movea_jsr_lea_bra`: Short code fragment that calls another routine, then copies d7 to a0, then calls another routine, then copies d7 to a1, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `build_dos_message_and_branch`: Copies d7 into a0, then writes a sequence of longwords through a0: two zeroed longwords, followed by four immediate constants (82, 1773, 879, 512), the ASCII string 'DOS' padded with a null byte, and the value of a3.
- `parse_path_and_copy_segment`: Calls a setup routine and validates a pointer against a global in a5.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then loads 0 into d1, then jumps to another point in the code.
- `copy_data_with_buffer_management`: Validates a structure pointer, computes available space by subtracting an offset from a size field, clamps a requested length to that space, then either copies bytes directly from a source buffer or manages a secondary buffer of 1024 bytes allocated via a library call; it copies data byte-by-byte in loops and calls another routine for bulk copies when the remaining length fits.
- `copy_data_into_ring_buffer_with_flush`: Validates that offset 20 of the structure in a4 points to an expected block by comparing against a5.
- `frag_move_movea_jsr_bra`: Short code fragment that copies d6 to d0, then copies d7 to d1, then copies the memory at an offset from a0 to a0, then copies d5 to a1, then calls another routine, then copies the memory at an offset from a4 to d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 254 into d2, then jumps to another point in the code.
- `allocate_file_and_store_offset`: Calls three sub-routines in sequence to prepare and allocate memory using the pointer in d7.
- `allocate_pool_and_free_buffer`: Calls three sub-routines in sequence to prepare and allocate memory using the pointer in d7.
- `free_fragment_buffers_on_match`: Loads a pointer from offset 20 of the structure in a4 and compares it against the value at offset 12 of that structure with a5; if they differ it branches away.
- `frag_movea_move_beq_bmi_add_bra`: Short code fragment that copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d1, then branches if the last result was zero, then branches if the last result was negative, then adds the memory at an offset from a0 to d2, then jumps to another point in the code.
- `frag_add_cmp_bhi_move_moveq_bra`: Short code fragment that adds the memory at an offset from a0 to d2, then compares d2 with the memory at an offset from a0, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a0 to d0, then copies d2 to the memory at an offset from a0, then loads 0 into d1, then jumps to another point in the code.
- `frag_moveq_not_bra_2`: Short code fragment that loads 255 into d0, then loads 36 into d1, then inverts d1, then jumps to another point in the code.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_2`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_3`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `shift_string_left_and_store_length`: Copies bytes from a0 forward one position until a zero byte, then writes the byte count into the slot before the shifted string and returns.
- `allocate_and_initialize_file_structure`: Calls another routine to get a pointer, allocates 264 bytes of memory via a library call, initializes fields at offset 28 to -3 and at offset 148 with a size value, then calls a comparison routine; on success it stores four registers (d4, d2, a5, a3) into the allocated structure and returns it, or frees the allocation and returns zero on failure.
- `free_fragment_and_buffers`: If the pointer in d0 is null it returns; otherwise it checks that offset 12 of the structure matches a global variable, clears that field to zero, then frees the buffer at offset 4 and the buffer at offset 260 via two memory-free calls.
- `allocates_and_normalizes_path`: Allocates memory via CreatePool for a combined path string, copies two input path segments separated by a slash character into it, then normalizes the result by collapsing consecutive slashes and stripping trailing slashes from directory components.
- `compare_two_data_blocks`: Calls a comparison routine twice: first with a source pointer, a destination pointer, and a length of 12 bytes, then with another pair and a length of 44 bytes.
- `frag_move_cmpm_bne_tst_movea_rts`: Short code fragment that copies a0 to the stack, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `open_library_and_install_handler`: Saves registers d1-d3, d5-d7, a1-a2, a4-a6 into a global buffer along with the return address from the stack, then opens a library via OldOpenLibrary using a path string.
- `copy_data_and_allocate_resource`: Saves registers d2-d7 and a2-a6 into a global buffer, copies the return address from the stack into that buffer at offset 44, then enters a byte-copy loop transferring d0 bytes from a0 to a table.
- `open_library_and_close_it`: Passes a constant tag of 1005 in d1 and calls an open function through a global library pointer stored at offset -30 from that pointer, saving the returned handle in d7.
- `frag_or_ori_addi_pea_move_rts`: Short code fragment that merges d0 into d4, then merges 0 into d7, then merges 0 into d0, then merges 171 into d0, then merges 0 into d2, then adds 14 to the memory just below a2 (moving a2 down), then pushes the address of a location in the code onto the stack, then copies 20153 to the memory at an offset from a3, then copies the top of the stack to the memory at an offset from a3, then returns.
- `frag_cmpi_bne_pea_move_rts`: Short code fragment that compares the memory at an offset from a3 with an address, then branches if the last result was not zero, then pushes the address of a location in the code onto the stack, then copies 20153 to the memory at an offset from a3, then copies the top of the stack to the memory at an offset from a3, then returns.
- `patch_interrupt_vectors`: Checks a global variable for a specific value and if matching, patches three interrupt vector locations with jump instructions and their corresponding return addresses.
- `frag_move_andi_movea_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then masks d0 with an address, then copies d0 to a2, then returns.
- `frag_move_andi_movea_rts_2`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with an address, then copies d0 to a2, then returns.
- `frag_move_andi_movea_rts_3`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with an address, then copies d0 to a2, then returns.

### B

- `setup_game_environment`: Initializes game resources by allocating memory, setting up task structures, and managing system ports while performing various setup operations before entering the main game loop.
- `frag_tst_beq_jsr_movea_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then loads 0 into d0, then copies a fixed memory address to a7, then returns.
- `combines_bitplane_rows_into_buffer`: Loops over a block of 16-bit words starting at a fixed source address, ORs five source rows together and inverts the result into one destination row, and copies the source rows to five further destination rows at fixed offsets.
- `call_super_state`: Wrapper that calls the exec library function SuperState and returns its result to the caller.
- `call_user_state`: Wrapper that calls the exec library function UserState and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move_beq_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `scan_directory_handle`: Locks a directory using a fixed path string, examines its contents to retrieve file information, and stores the resulting lock handle for later use in file operations.
- `scan_directory_entries`: Repeatedly calls the DOS directory-scan function on a directory handle, and for each entry found calls two other routines; when the scan returns zero it reads the DOS error code, then closes the handle.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies a1 to d1, then copies d0 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `writes_null_terminated_string`: Counts the bytes of the null-terminated string at the address in d0 by scanning forward one byte at a time, then passes the string and that count to the DOS write call on the standard output handle.
- `frag_move_bsr`: Short code fragment that copies 10 to d0, then calls another routine, then copies 13 to d0.
- `frag_movem_move_lea_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies d0 to the memory at a1, then copies a1 to d2, then copies 1 to d3, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a fixed memory address to d1, then copies 500 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `handle_character_input`: Clears a memory location at a fixed address, calls another routine to process input, handles special control characters by branching to different routines, and stores character data sequentially in memory.
- `frag_clr_suba_move_movem_rts`: Short code fragment that clears the memory at a2 (advancing a2), then subtracts 1036 from a2, then copies a2 to a fixed memory address, then restores saved registers from the stack, then returns.
- `process_input_byte`: Compares an address with a fixed value and branches based on equality, writes specific byte values to a register before calling other routines, and manages a decrementing counter in a register.
- `frag_move_lea_movea_jsr_clr_rts`: Short code fragment that copies 1 to d3, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies a1 to d2, then copies a fixed memory address to a6, then calls another routine, then clears d0, then copies a fixed memory address to d0, then returns.
- `frag_move_bsr_beq_rts`: Short code fragment that copies 1006 to d2, then calls another routine, then branches if the last result was zero, then copies an address to d2, then copies an address to d3, then calls another routine (2 times in a row), then returns.
- `initialize_game_resources`: Initializes various game data sections by copying blocks of memory from fixed source addresses to destination addresses, with each operation involving a specific size and a check for successful completion before proceeding to the next block.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_3`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_4`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_5`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_6`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_7`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_8`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_9`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_10`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_11`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_12`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_13`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_14`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_15`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_16`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_17`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_18`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_19`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_20`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_write`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_read`: Wrapper that calls the dos library function Read and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `garbage_data_not_code`: A sequence of instructions decoded from a data gap that was never reached during execution.
- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_ori_jmp`: Short code fragment that merges 0 into d1, then jumps to another point in the code.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_58`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_59`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_bra_3`: Short code fragment that loads 237 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 238 into d0, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 239 into d0, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 240 into d0, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 241 into d0, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 242 into d0, then jumps to another point in the code.
- `frag_moveq_bra_10`: Short code fragment that loads 243 into d0, then jumps to another point in the code.
- `frag_moveq_bra_11`: Short code fragment that loads 244 into d0, then jumps to another point in the code.
- `frag_moveq_bra_12`: Short code fragment that loads 113 into d0, then jumps to another point in the code.
- `frag_moveq_bra_13`: Short code fragment that loads 109 into d0, then jumps to another point in the code.
- `frag_moveq_bra_14`: Short code fragment that loads 245 into d0, then jumps to another point in the code.
- `frag_moveq_bra_15`: Short code fragment that loads 246 into d0, then jumps to another point in the code.
- `frag_moveq_bra_16`: Short code fragment that loads 247 into d0, then jumps to another point in the code.
- `frag_moveq_bra_17`: Short code fragment that loads 248 into d0, then jumps to another point in the code.
- `frag_moveq_bra_18`: Short code fragment that loads 66 into d0, then jumps to another point in the code.
- `frag_moveq_bra_19`: Short code fragment that loads 65 into d0, then jumps to another point in the code.
- `frag_moveq_bra_20`: Short code fragment that loads 250 into d0, then jumps to another point in the code.
- `frag_moveq_bra_21`: Short code fragment that loads 253 into d0, then jumps to another point in the code.
- `frag_moveq_bra_22`: Short code fragment that loads 93 into d0, then jumps to another point in the code.
- `frag_moveq_bra_23`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_nop_bra_2`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_nop_bra_3`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `increment_word_at_offset`: Adds one to the 16-bit value at offset 32 from the base pointer in A6, then returns.
- `jump_vector_entry_60`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_61`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_62`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_63`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_64`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_subq_pea_bra`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_2`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_3`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_4`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_5`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_6`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_move_lea_rts`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_65`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_display_and_reapply`: If the zero flag is clear, calls an external routine at an absolute address, sets d3 to 64, and calls two subroutines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_chipset_and_clear_memory`: Sets the stack pointer, zeroes chip RAM from address 61440 for 1024 longs and fast RAM from an address to an address, installs a vblank handler vector, disables then re-enables interrupts via INTENA, calls a routine at an indirect address, and jumps to another routine.
- `handle_vblank_interrupt_timing`: Saves all registers, increments a global frame counter at address 75128, then checks bit 4 of INTREQR (vertical blank).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_and_set_display_registers`: Copies words from a fixed source table into the buffer pointed to by a1 in a loop controlled by d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception.

### SPACE (raw code file, load address unknown)

- `initialize_hardware`: Sets up system registers including DMA and interrupt control, clears memory regions, and performs a series of hardware initialization operations before jumping to another routine.
- `frag_movea_move_cmp_beq_lea_cmpi_bne_rt`: Short code fragment that copies an address to a0, then copies a fixed memory address to d0, then compares d0 with the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then compares the memory at a0 with 65535, then branches if the last result was not zero, then copies 255 to d0, then returns.
- `frag_move_addi_and_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 4 to a fixed memory address, then copies 0 to d0, then adds 4 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 4080, then copies d0 to a fixed memory address, then returns.
- `search_table_for_terminator`: Loads a base address into a0, reads a word from global address 74202 into d0, and compares it with the word at (a0).
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `frag_move_cmp_beq_and_bne_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was zero, then masks d0 with 4080, then branches if the last result was not zero, then returns.
- `frag_move_cmp_ble_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 208, then branches if the comparison was less or equal, then calls another routine, then returns.
- `frag_add_move_rts`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_cmp_beq_and_bne_rts_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was zero, then masks d0 with 4080, then branches if the last result was not zero, then returns.
- `frag_move_cmp_ble_sub_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 64, then branches if the comparison was less or equal, then subtracts 1 from d0, then copies d0 to a fixed memory address, then returns.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `scan_table_for_free_slot`: Loads an absolute address into a0, clears d7, then loops: checks if the word at offset 0 of the structure pointed to by a0 equals -1 (if so exits), otherwise checks if the word at offset 14 is not -1 (if so exits).
- `dispatch_object_type_word`: Reads the 16-bit type word at offset 8 of the structure in a0 and branches to one of two targets based on whether it equals 1, 4, or 6 (first group) or equals 2 (second target), falling through to a third branch if none match.
- `check_object_screen_bounds_collision`: Reads a type word at offset 10 of the structure in a0 and exits if it is less than or equal to 1 or greater than or equal to 7.
- `frag_movea_clr_cmpi_bne_lea_add_cmp_rts`: Short code fragment that copies 86016 to a0, then clears d7, then compares the memory at a0 with 65535, then branches if the last result was not zero, then loads the address of the memory at an offset from a0 into a0, then adds 1 to d7, then compares d7 with 128, then branches if the last result was not zero, then returns.
- `tick_timer_dispatch_unit_type`: Checks whether the word at offset 14 of the structure in a0 equals -1 (sentinel) and exits early if so; otherwise decrements the 16-bit timer at offset 12, and when it reaches -1, calls a random-number routine to produce either 1 or 2 which is stored back into offset 12 as a new countdown value.
- `advance_type_counter_with_wrap`: Compares the word at offset 10 of the structure in a0 against zero and branches away if nonzero.
- `copy_entry_from_table_by_index`: Reads a word at offset 10 of the structure in a0, multiplies it by 8 to form a byte offset, then adds that offset to base address 726FA to get a destination pointer in a1.
- `cycle_index_and_copy_table_entry`: Stores 4 into offset 12 of the structure in a0, increments the word at offset 10, and checks if it equals 4.
- `advance_frame_counter_and_copy_entry`: Sets a 16-bit field at offset 12 of the structure in a0 to 4, increments a 16-bit counter at offset 10, and calls another routine when that counter reaches 6.
- `frag_addi_cmpi_bne_jsr_jmp`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 4, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_move_clr_asl_movea_adda_jsr_jmp`: Short code fragment that copies 10 to the memory at an offset from a0, then clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 3, then copies an address to a1, then adds d0 to a1, then calls another routine, then jumps to another point in the code.
- `advance_subunit_and_load_table`: If the 16-bit counter at offset 10 of the structure in a0 is less than 3, it calls a random-number routine, masks the result to the low 2 bits, adds 4, stores the value at offset 12, and increments the counter; if the counter then equals 3 it resets it to zero.
- `frag_cmpi_beq_move_addi_bne_jsr_bra`: Short code fragment that compares the memory at an offset from a0 with 3, then branches if the last result was zero, then copies 4 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 9, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_addi_cmpi_bne_jsr_jmp_2`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 7, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_move_clr_asl_movea_adda_jsr_jmp_2`: Short code fragment that copies 3 to the memory at an offset from a0, then clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 3, then copies an address to a1, then adds d0 to a1, then calls another routine, then jumps to another point in the code.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `iterate_and_initialize_structures`: Calls an external routine, masks its return value to 5 bits, adds 16, and stores the result into a global variable.
- `initialize_entity_from_globals`: Computes a position by reading two global variables, multiplying one by 16, adding the other plus 304, and stores the result at offset 2 of the structure in a0.
- `scan_table_entries_for_sentinel_values`: Loads a base address into a0 and reads a 16-bit count from a global word at offset 16, decrements it by one, then loops that many times checking each entry's first word against the sentinels -1, 1, and 3.
- `check_object_screen_bounds`: Reads screen width and height from two global words, then checks whether a 16-by-40 pixel box centered on the object coordinates at offsets 2 and 4 of the structure in a0 falls within those bounds.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_jmp_2`: Short code fragment that copies 2 to the memory at a0, then copies 148 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_beq_bra`: Short code fragment that compares the memory at a0 with 1, then branches if the last result was zero, then compares the memory at a0 with 2, then branches if the last result was zero, then compares the memory at a0 with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_subi_bpl_move_addi_cmpi_bne_bra`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then copies 4 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 152, then branches if the last result was not zero, then copies 255 to the memory at a0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `decrement_counter_call_routine`: Decrements a 16-bit counter at offset 12 of the structure pointed to by a0; if the result is non-negative it returns immediately, otherwise it saves two words from offsets 2 and 4 into registers d2 and d3, loads offset 10 into d0, calls another routine, restores the saved values, resets the counter at offset 12 to zero, then increments a word at offset 6.
- `frag_move_bra_3`: Short code fragment that copies 152 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_timers_and_positions`: Decrements a countdown at offset 20 of the entity in a0, and when it reaches zero resets it to two, cycles a frame index at offset 12 masked to four values, sets an animation counter at offset 6, decrements another timer at offset 22 (re-randomizing it from a global routine when expired), reads coordinates from globals, calls a positioning routine, and copies back the updated position.
- `clear_buffers_and_copy_tiles`: Clears four longwords at a time from address a fixed address up to address a fixed address, then calls another routine.
- `increment_character_value`: Increments a character value at a memory location and handles overflow conditions by resetting to zero when reaching the maximum allowed value.
- `frag_dbra_jsr_movem_rts`: Short code fragment that loops back while counting down d0, then calls another routine, then restores saved registers from the stack, then returns.
- `load_and_process_data`: Loads data from memory locations, performs bit operations on values, and copies processed data to another memory area in a loop until completion.
- `copy_character_bitplane_data`: Reads a byte from the buffer in a0, substitutes 58 if it equals 32, shifts right by 2 and multiplies by 160 to compute a source offset into the table at a fixed address, adjusting by bit tests on bits 1 and 0.
- `setup_dma_and_copy`: Sets up DMA configuration by writing specific values to hardware registers, calls routines to perform memory operations, and copies data between memory locations with conditional logic based on byte comparisons.
- `compare_memory_blocks`: Compares bytes from two memory locations using a loop that advances both pointers until completion, and branches based on comparison results to different sections of code.
- `copy_memory_block`: Copies a block of memory from one location to another using a loop that advances both source and destination pointers until completion.
- `update_display_buffer`: Updates display buffer contents by copying bytes between memory locations, calls library routines for graphics processing, and manages DMA settings before returning.
- `frag_btst_beq_move_cmp_bne_bra`: Short code fragment that tests bit 2 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 64, then branches if the last result was not zero, then copies 59 to the memory at a6, then jumps to another point in the code.
- `frag_sub_move_bra`: Short code fragment that subtracts 1 from d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_btst_beq_move_cmp_bne_bra_2`: Short code fragment that tests bit 3 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 59, then branches if the last result was not zero, then copies 64 to the memory at a6, then jumps to another point in the code.
- `frag_add_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_movea_move_dbra_jsr_rts`: Short code fragment that copies an address to a6, then copies 7 to d0, then copies the memory at a6 (advancing a6) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine (4 times in a row), then returns.
- `handle_audio_dma_operations`: Handles audio and DMA operations including setting up audio registers, reading joystick data, managing interrupt flags, and performing various bit manipulations on hardware registers.
- `process_data_until_terminator`: Computes a destination address at a fixed address from d0 and d1 (multiplied by 640), stores it in a3, then calls another routine.
- `copy_mapped_bitplane_rows`: Reads a byte from the buffer in a0, masks with 63, shifts right by 2, multiplies by 160, and adjusts by bit tests on bits 1 and 0 to compute an offset into the source table at a fixed address.
- `frag_move_dbra_rts_4`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `check_and_update_pointer`: Reads a global word at a fixed address, shifts it right by 4, adds another global word at a fixed address, then loads a pointer from a global variable at a fixed address.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to a1, then copies d1 to the memory at a1, then jumps to another point in the code.
- `copy_tile_data_to_buffer`: Reads word indices from a table at a fixed address, multiplies each by 160 and adds a fixed address to locate source tile data.
- `iterate_table_entries_with_sentinel_check`: Calls another routine via jsr, then loads a base address into a0 and a secondary address into a1, clears a counter d7, and loops up to sixteen times checking each entry's first word against -1.
- `copy_interleaved_word_blocks`: Reads a pointer from offset 24 of the structure in a0 and stores it at offset 28, then derives five pointers spaced sixteen kilobytes apart.
- `scan_structures_and_branch_on_flag`: Loads a structure pointer into a0 and a data pointer into a1, clears d7 as a counter.
- `blend_bitplane_masks_with_source`: Loops 16 times over structures in a0, reading a base pointer from offset 24 to form five destination pointers spaced 16384 apart.
- `scan_structures_and_branch_on_flag_alt`: Loads a structure pointer into a0 and a data pointer into a1, clears d7 as a counter.
- `copy_bitplane_data_when_flag_set`: Checks if offset 28 of the structure in a0 equals -1 and skips if so, then checks if offset 0 equals 255 and sets it to -1.
- `scan_and_advance_fragment_pair`: Loads two absolute addresses into a0 and a1, clears d7 as a counter, then checks whether the word at offset zero of the structure in a0 equals minus one; if not, it branches away.
- `frag_move_bra_4`: Short code fragment that copies 65535 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 255 to the memory at a0, then jumps to another point in the code.
- `render_and_shift_fragment`: Computes a source address from global variables and an offset stored at offset 2 of the structure in a0, then copies sixteen rows of word data from that source into the buffer in a1, clearing padding words between each row.
- `frag_movem_clr_cmp_ble_or_sub_bra`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compute_table_index_from_bounds`: Subtracts d0 from d2 to get a difference, stores it in d2 and copies it to d0 as the upper bound.
- `frag_movem_clr_cmp_ble_or_sub_bra_2`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra_2`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compute_bitwise_match_offset`: Computes a difference between two 16-bit values, determines a power-of-two alignment mask by progressively shifting and testing, then compares the masked operands to select one of four sub-offsets (0, 2, 4, or 8).
- `adjust_index_via_shifted_comparisons_2`: Compares d1 shifted right by 1 against d0, incrementing d4 by 2 when less; then compares d1 shifted left by 1 against d0, adding another 2 if still less; finally compares d0 shifted right by 1 against d1, adding a last 2 if greater.
- `initialize_entries_in_table`: Iterates through a table of 64 entries starting at a fixed address, each entry being 16 bytes apart.
- `render_sprite_rows_to_chipmem_2`: Iterates over 64 sprite slots starting at a fixed table address, computing a chip memory destination from each slot's position fields.
- `deactivate_sprite_slot`: Marks the sprite slot pointed to by a0 as inactive by writing -1 at offset 0, then computes a chip memory destination from the word at offset 8 shifted left by 6 plus a base of a fixed address and the word at offset 12 shifted left by 3 plus 16, and writes -1 to the word at offset 6 of that computed address.
- `render_sprite_rows_to_chipmem`: For each sprite slot (type 2) found by scanning the entity table, computes a chip memory destination from a global scroll offset shifted right by four and a masked field at offset 4 of the structure multiplied by 80, then copies five rows of word data from a source buffer indexed by a register value multiplied by 320 into that destination with a stride of 80 bytes per row.
- `frag_move_jmp_3`: Short code fragment that copies 16 to the memory at an offset from a0, then jumps to another point in the code.
- `copy_tile_data_to_chipmem`: Computes a destination address in chip memory from d0, a global variable shifted right by 4, and a masked value at offset 4 of the structure in a0 multiplied by 80.
- `scan_and_validate_entry_table`: Computes an index from two global variables by shifting one left by 4, adding the other, then shifting right by 4, and stores the result to a global variable.
- `frag_clr_move_lsr_add_sub_bpl_jmp`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 4, then adds 2 to d0, then subtracts a fixed memory address from d0, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `spawn_objects_from_template_list`: If the type word in d0 is less than 28, clears the word at offset 14 of the structure in a0 and iterates over six sub-records starting at offset 16.
- `copy_records_and_blit_sprites`: Copies word fields from source structures in a0 and a1 into a destination at a2, calls another routine with computed coordinates, then copies 39 longwords from a chip-memory table to a sprite buffer.
- `process_tile_data`: Processes tile data by performing bitwise AND operations between source and destination data, then OR operations to combine results, storing the final values back to the destination structure.
- `copy_sprite_attributes`: Copies sprite attribute data from a calculated memory location to specific global variables based on input parameters.
- `initialize_memory_blocks`: Initializes multiple memory blocks with a fixed address values, first clearing 64 blocks of 4 words each, then 128 words starting at address a fixed address, and finally 16 blocks of 8 words each.
- `validate_pointer_before_copy`: Masks d0 to 16 bits, shifts it left by 2, adds a base address, and dereferences the result into a0.
- `copy_structured_records_with_terminators`: Copies six words from the source at a0 to offsets 2 through 12 of the destination at a1, then stores -1 at offset 14.
- `frag_clr_lea_jmp`: Short code fragment that clears the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `initialize_bitplane_coordinates`: Clears a global variable, calls an external routine three times, then another routine twice.
- `frag_add_jsr_movea_move_or_rts`: Short code fragment that adds a fixed memory address to d0, then adds 24 to d0, then calls another routine, then copies 61440 to a0, then copies d4 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then copies d4 to the memory at an offset from a0, then merges 128 into d2, then copies d2 to the memory at an offset from a0, then returns.
- `shift_and_combine_coordinates`: Shifts the value in d0 right by one bit, combines it with values from d1 through bit operations, and returns a 32-bit result in d2.
- `copy_tile_rows_to_buffers`: Computes two source addresses by multiplying d0 by 192 and adding fixed base offsets, then copies 16 rows of 4 words each from both sources into the buffers pointed to by a4 and a5.
- `adjust_coordinate_value`: Reads a value from a global memory location, modifies it by adding 2 and masking with 4094, then uses this adjusted value as an address to read another value.
- `iterate_tile_entries`: Iterates through tile data entries, performs arithmetic operations on coordinates, calculates memory addresses using bit shifts, and calls another routine to process the tile information.
- `update_object_data`: Updates object data by copying values from a source buffer to an object structure, handling termination conditions and maintaining proper indexing through a loop.
- `copy_pattern_data_to_buffer`: Masks d0 to 4 bits, scales it by 4, and uses it to index into a table of pointers at a fixed address to load a source pointer.
- `copy_word_table_by_nibble_index`: Masks d0 with 15 to select a source pointer from a table of pointers at address a fixed address, then loops 32 times copying words from that source into consecutive word locations starting at the global variable at a fixed address.
- `copy_bitplane_data_to_chipmem`: Uses nested loops over a row counter (0 to 11) and a column counter (0 to 39) to copy data from a source table indexed by a lookup value at a fixed address scaled by 160, into five interleaved bitplane destinations in chip memory starting at a fixed address with a stride of 1280 per row.
- `frag_move_add_and_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then masks d0 with 15, then compares d0 with 0, then branches if the last result was zero, then returns.
- `advance_scroll_position_counter`: Increments a global word counter and compares it to 20; when equal, increments a second global coordinate by 20 and checks if it reaches 160, resetting both counters and a third global to zero, clearing a flag, calling another routine, then invoking two drawing routines with computed offsets before calling a final routine.
- `draw_two_adjacent_map_columns`: Reads two global word values as coordinates, adds twenty to each to form the first argument pair and calls another routine, then decrements the first coordinate by one and adjusts the second by nineteen to form a second argument pair and calls the same routine again.
- `copy_color_data_planes`: Copies 16-bit color words from a source table at chip RAM offset a fixed address into five separate bitplane destinations in chip RAM, using indexed addressing with offsets of 32768, 49152, and 65536 bytes.
- `frag_tst_beq_jsr_clr_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then jumps to another point in the code.
- `advance_wrapped_counter_and_load`: Increments a global word counter, masks it with 31 to keep only the low 5 bits, stores it back, clears bit 0 of the masked value by shifting right then left, adds the result as a byte offset to a base address, reads a 16-bit word from that location, and stores it into another global variable.
- `read_joystick_input`: Reads joystick input from hardware registers, performs bitwise operations to determine button states, and stores the result in a global variable.
- `update_color_palette`: Calculates color values based on input data, writes these values to multiple color registers, and updates a palette table with 32 color entries.
- `initialize_display_registers`: Waits for a specific interrupt signal, configures display timing and DMA control registers, clears memory areas, and sets up copper list pointers for video rendering.
- `frag_move_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 1 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 10240 to a fixed memory address, then copies 64 to a fixed memory address, then copies 400 to a fixed memory address, then copies 33281 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 4 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33284 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
