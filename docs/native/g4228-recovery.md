# Game 4228 (LEDStorm v2.0 0934): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04228). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1589684 top-level bytes in 47 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 106 raw-word lines |
| Functions named and described | pass, 227 of 227 named (0 author symbols), 227 of 227 described (96 by rule, 123 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3043 of 3043 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 507279 |
| code | 12142 |
| data | 1070245 |
| padding | 18 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 949 | 54 |
| KDM_EA | 1 | 889 | 61 |
| KeyDiskMaker | 1 | 894 | 61 |
| boot | 1 | 17 | 1 |
| led | 1 | 11 | 1 |
| music.dat | 1 | 182 | 1 |
| qc | 1 | 534 | 30 |
| serialno | 1 | 147 | 15 |
| boot | 1 | 17 | 1 |
| endcli | 2 | 117 | 2 |

## Cases handled

- LEDStorm_v2.0_0934/LEDStorm_v2.0_0934.hdf: hard-disk image (AmigaDOS OFS, 1760 blocks): its filesystem parses and all 45 files in it are byte-identical to the extracted tree LEDStorm_v2.0_0934_hdf, which is recovered file by file; no block outside the filesystem holds data
- LEDStorm_v2.0_0934/LEDStorm_v2.0_0934_hdf/LEDStorm/data/led: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `perform_io_retry_loop` (KDM_EA): Sets up an IORequest structure and calls a routine to perform IO, then checks the error byte and retries the operation up to two times if the error is zero. Kind: track/disk integrity check. Pass path: cVar2 == 0 (io_Error == 0) and bVar4 == true.
- `call_do_i_o` (KDM_EA): Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller. Kind: track/disk integrity check. Pass path: io_Error == 0.
- `execute_io_request` (KDM_EA): Configures an IORequest with a command, two shifted values from d0 and d1, and a pointer from a global, then calls a routine and returns the error byte. Kind: track/sector read check. Pass path: exec_DoIO returns 0 (no error), io_Error is 0.
- `execute_io_with_fallback` (KDM_EA): Performs an IO operation with command 3, and if the error byte is zero, performs a second IO operation with command 4. Kind: disk track/sync check. Pass path: the branch where io_Error == 0 is taken, followed by a second DoIO call (likely a cleanup or verification command).
- `configure_dma_hardware` (KDM_EA): Calls two routines, then writes various values to custom hardware registers including DSKLEN, DSKPTH, ADKCON, DSKSYNC, DMACON, and INTREQ, before calling two more routines. Kind: disk hardware/sync check. Pass path: the branch taken when the hardware sync/length parameters are accepted by the custom chip.
- `setup_dma_with_conditional_logic` (KDM_EA): Calls two routines, writes to DSKLEN, DSKPTH, and ADKCON, calls a third routine, and if d1 is not less than 60, writes to DMACON, INTREQ, and DSKLEN before calling two more routines. Kind: disk hardware/parameter validation. Pass path: the execution continues to the subsequent instructions (u1__sub_0A66) after the hardware configuration and DMA setup.
- `frag_lea_move_addq_bclr_rts` (KDM_EA): Short code fragment that loads the address of a fixed memory address into a0, then copies d1 to the memory at a0, then copies a location in the code to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to the memory at a0, then returns. Kind: bit-masking hardware register check. Pass path: the routine completes without triggering a crash or infinite loop, allowing the subsequent bsr.w an address to execute normally.
- `modify_ciab_register` (KDM_EA): Reads CIAB PRB, clears specific bits based on values in two global variables, and writes the modified byte back to CIAB PRB after performing a loop. Kind: disk hardware/register configuration check. Pass path: the instruction after the call (addq.l #an address, d4).
- `clear_ciab_bit` (KDM_EA): Reads CIAB PRB, clears a bit at an offset determined by a global variable, and if a second global variable is non-zero, clears another bit before writing the result back to CIAB PRB. Kind: disk hardware status bit manipulation. Pass path: the branch following the bitwise check (e.g., the instruction at an address in sub_0AC2).
- `perform_io_loop` (KeyDiskMaker): Performs a loop up to 3 times that sets up an IORequest with command 11 and specific parameters, calls a routine to execute the IO, and checks the error status; if the error is zero, it attempts command 2 and potentially calls another routine. Kind: track/sector read check. Pass path: io_Error == 0 and the loop continues/terminates via the dbra/bne logic.
- `call_do_i_o_2` (KeyDiskMaker): Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller. Kind: track/disk integrity check. Pass path: io_Error == 0.
- `execute_io_request_2` (KeyDiskMaker): Sets up an IORequest with command 2 and specific data derived from d0 and d1, calls a routine to execute the IO, and returns the error byte. Kind: trackdisk.device I/O (likely custom track/sector read). Pass path: exec_DoIO returns 0 (no error), io_Error is 0.
- `execute_io_sequence` (KeyDiskMaker): Sets up an IORequest with command 3 and specific data, calls a routine to execute the IO, and if the error is zero, performs a second IO with command 4. Kind: track/disk integrity check. Pass path: io_Error == 0 branch (exec_DoIO with io_Command 4).
- `configure_custom_hardware` (KeyDiskMaker): Calls two routines, then writes several values to the custom hardware registers at offset a fixed address, including DSKLEN, DSKPTH, ADKCON, DSKSYNC, DMACON, and INTREQ, before calling two more routines. Kind: disk hardware/sync check. Pass path: the branch taken when the hardware sync/length check succeeds (indicated by the bne.b an address instruction skipping the error/failure path).
- `setup_dma_and_hardware` (KeyDiskMaker): Calls two routines, writes values to DSKLEN, DSKPTH, and ADKCON at offset a fixed address, calls another routine, writes a constant to DSKLEN and INTREQ, writes a constant to two locations at offset a fixed address, and calls three more routines. Kind: disk hardware/parameter configuration for custom loading. Pass path: sub_0998 continues to subsequent initialization/loading steps.
- `frag_lea_move_addq_bclr_rts_2` (KeyDiskMaker): Short code fragment that loads the address of a fixed memory address into a0, then copies d1 to the memory at a0, then copies a location in the code to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to the memory at a0, then returns. Kind: bitmask/register manipulation check. Pass path: the routine modifies a specific bit in the CIAB_PRB hardware register based on a value derived from a memory offset, likely checking for a specific hardware state or bit-pattern response characteristic of a custom disk format or hardware do.
- `modify_ciab_register_2` (KeyDiskMaker): Reads a byte from the CIAB PRB register, performs bitwise operations to clear specific bits based on values in two global variables, and writes the result back to the register. Kind: hardware register/status bit manipulation. Pass path: the code following the call (addq.l #an address, d4; bra.b an address).
- `modify_cia_port` (KeyDiskMaker): Reads a byte from the CIAB_PRB register, performs bitwise operations using values from two constants, and writes the result back to the CIAB_PRB register. Kind: hardware-based bit manipulation/check. Pass path: the branch where the bitwise modification of CIAB_PRB is completed and the code proceeds to the subsequent instructions (e.g., the instructions following the bsr.w an address call).
- `perform_io_request` (qc): Sets up an IORequest structure with bit-shifted values and calls a system function to perform an I/O operation, then processes the error status. Kind: track/disk integrity check. Pass path: io_Error == 0.
- `frag_movem_movea_move_jsr_rts` (qc): Short code fragment that saves registers on the stack, then copies a location in the code to a1, then copies 9 to the memory at an offset from a1, then copies 0 to the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine, then copies a location in the code to a1, then copies the memory at an offset from a1 to d0, then restores saved registers from the stack, then returns. Kind: track/disk integrity check via trackdisk.device. Pass path: the execution continues to the next instruction (the code following the bsr/call, implying the io_Error was 0 or the IO operation succeeded).

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `update_indirect_pointers`: Sets bit 7 and bit 6 of a byte at an offset from a pointer in a2, sets bit 3 of a word at a5, stores a value in a global variable, and calls four different routines via pointers at offsets 96, 52, 100, and 2 from a pointer in a0.
- `calculate_and_update_structure_fields`: Calculates a value using multiplication and division based on data from a table, stores the result in a structure at offset 198, and conditionally calls another routine to update specific bytes in a structure using values from a table and offsets.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `execute_recursive_bit_manipulation`: Clears a bit at an offset from a3, and if it was set, sets bit 1 of offset 64 of a3 and calls itself in a loop while incrementing offset 294 of a3.
- `frag_movem_movea_clr_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then clears d0, then copies 32768 to d1, then calls another routine, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `call_set_s_r`: Library stub: loads its arguments and the exec library base, calls SetSR and returns its result to the caller.
- `frag_move_bra_2`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_3`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_movem_move_tst_beq_bsr_jmp`: Short code fragment that loads the address of the memory at an offset from a5 into a6, then saves registers on the stack, then copies the memory at a1 to d0, then tests d1, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then calls another routine, then jumps to the address in a6.
- `branch_to_subroutine`: Loads a value into a2 and calls a routine via a pointer in a2, then branches to another location if d0 is non-zero.
- `allocate_and_initialize_library`: Allocates 32768 bytes of memory, sets bit 4 of a byte at offset 16 of the new memory, stores a global variable address at offset 28, calls a routine via a pointer in a6, sets two 32-bit values at offsets 32 and 36 of a structure, and calls a routine using a pointer in a4.
- `wait_for_dos_message`: Calls a routine to find a task, builds a stack frame containing a string and several zeroed values, calls a routine via a pointer in a6, and performs a loop that iterates through a table to update values.
- `transfer_memory_blocks`: Calls another routine, then performs a series of memory copies between buffers pointed to by a0 and a1, using a loop that decrements a counter in d0.
- `frag_movea_move_jsr_moveq_bra`: Short code fragment that copies d2 to a1, then copies the memory at a1 to d0, then calls wait_for_dos_message, then loads 0 into d0, then loads 103 into d1, then jumps to another point in the code.
- `execute_sequence_of_calls`: Calls three different routines and then branches to a previous location if d0 is not zero after the third call.
- `copy_data_with_loop`: Calls two different routines and then enters a loop that copies bytes from a source to a destination while incrementing a pointer and checking a condition.
- `frag_bsr_movea_jsr_lea_bra`: Short code fragment that calls another routine, then copies d7 to a0, then calls another routine, then copies d7 to a1, then loads the address of the memory at an offset from a1 into a0, then calls wait_for_dos_message, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_and_copy_data`: Initializes a memory block starting at d7 with several constant longwords, then enters a loop that searches for a specific byte, copies bytes to a new location, and calls another routine if certain conditions are met.
- `update_accumulator_value`: Adds a value from a structure in a4 to a value at offset 20 of a structure in a0, updates offset 20 of that structure, and calls another routine if the result exceeds a threshold.
- `frag_moveq_bra_5`: Short code fragment that loads 254 into d2, then jumps to another point in the code.
- `update_status_from_calls`: Calls three different routines, and if d0 is not zero after the third call, calls another routine and stores the resulting d0 into a memory offset of 36 from a pointer in d7.
- `loop_library_calls`: Calls three different routines, and if d0 is not zero, calls another routine and then a library call before branching back to the start of this routine.
- `manage_structure_offsets`: Calls another routine and then performs conditional arithmetic on values at offsets 24 and 28 of a structure in a4, potentially updating offset 20 of a structure in a0.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_2`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_3`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `decode_and_swap_bytes`: Decrements a counter in d0 based on a byte from a0, swaps bytes in a sequence, and writes a byte to a location relative to a0 before returning.
- `process_buffer_and_copy`: Calls another routine, then performs a library call with a modified value in d1, and if d0 is not zero, calls another routine, copies four longwords from registers to a memory location starting at a pointer incremented by 4, and then performs a series of library calls and branches.
- `frag_tst_beq_movea_move_moveq_not_jsr_j`: Short code fragment that tests d0, then branches if the last result was zero, then copies d0 to a1, then copies the memory at an offset from a1 to the stack, then loads 3 into d0, then inverts d0, then calls another routine, then copies the top of the stack to a1, then copies the memory just below a1 (moving a1 down) to d0, then jumps to another point in the code.
- `perform_string_search_and_copy`: Searches for a specific byte sequence within a buffer, and if found, performs a complex series of memory copies and byte manipulations involving multiple structures.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `frag_add_movea_cmpi_bne_move_bra`: Short code fragment that adds d0 to d0 (2 times in a row), then copies d0 to a0, then compares the memory at a0 with 3, then branches if the last result was not zero, then adds d1 to d1 (2 times in a row), then copies d1 to d7, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_global_constants_2`: Clears register d2, calls another routine, compares a longword at an offset of a1 to a constant, and if it matches, calls a third routine, sets d2 to zero, calls a fourth routine, and jumps to an address stored in a table.
- `frag_lea_movea_moveq_bsr_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to a2, then loads 0 into d2, then calls another routine, then jumps to another point in the code.
- `frag_move_moveq_bsr_addq_rts`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then copies 65535 to d3, then adds 4 to the top of the stack, then returns.
- `frag_move_cmp_beq_dbra_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then loops back while counting down d0, then returns.
- `skip_d2_pointer_chain_and_advance`: Loads d7 into a1, decrements d2 and, while non-negative, follows the pointer at (a1) and doubles it twice, then adds four to a1 and returns.
- `initialize_global_constants`: Clears d4 through d7, writes four specific longword constants to a table, clears a longword at a fifth location, and calls three routines.
- `process_nested_loops_2`: Calculates several values based on memory contents and constants, then enters a loop that adds a value to a memory buffer and performs bitwise checks to determine whether to continue or exit.
- `frag_lsl_btst_beq_bra`: Short code fragment that shifts d7 left by 1, then tests bit d5 of d7, then branches if the last result was zero, then tests bit d6 of d7, then branches if the last result was zero, then jumps to another point in the code.
- `process_nested_loops`: Tests bit 6 of d7 and branches if it is zero, otherwise enters a loop that adds d7 to values in a memory buffer pointed to by a0 and decrements d0 and d1 until they reach zero.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_memory_blocks`: Calculates a range based on a value in d0, enters a loop that calls a routine via a pointer in a6, and updates values in a memory buffer at a1 using an offset from a2.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_tst_beq_movea_adda_subq_bne_ad`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then tests d0, then branches if the last result was zero, then copies the memory at a0 to a0, then adds a0 to a0 (2 times in a row), then subtracts 1 from d0, then branches if the last result was not zero, then adds 4 to a0, then returns.
- `copy_and_clear_buffer`: Copies a block of longwords from a source at an offset from a6 to a destination at an offset from a1, then clears the remaining bytes in the destination buffer.

### KDM_EA

- `initialize_and_verify_library`: Clears a byte at an offset from a pointer, calls a routine to open a library, stores the result, and then calls a routine to close the library.
- `execute_conditional_sequence`: Calls a routine, then if the zero flag is clear, calls another routine twice, sets d2 to 79, and enters a loop that calls another routine and decrements d2 until it reaches -1.
- `frag_bsr_moveq_rts`: Short code fragment that calls another routine (2 times in a row), then loads 255 into d0, then returns.
- `initialize_data_tables_2`: Clears a range of memory, fills a subsequent range with 32-bit values of all ones using a loop, fills another range with zeros using a loop, copies a null-terminated string to a destination buffer, calls two routines via a pointer in a global variable, and calls three other routines before returning.
- `initialize_data_tables`: Clears a range of memory, fills a subsequent range with 32-bit values of all ones using a loop, fills another range with zeros using a loop, sets two 32-bit constants in a structure, and calls two different routines before storing a result in a memory location.
- `initialize_and_copy_table`: Clears 256 longwords in a table, copies 60 words from a global variable into that table, calls another routine to store the result at offset 4 of the table, and calls a third routine with d1 set to 2.
- `sum_table_elements`: Iterates through a table of longwords using a loop, adding the values to a running total in d0, and returns the negation of the result.
- `modify_bit_and_load_pointer`: Modifies a byte at an offset from a pointer, tests d0, and if non-zero loads a pointer from a table into a0 and then loads another pointer from an offset of a0 into a0.
- `frag_moveq_bra`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `clear_bits_in_table`: Performs a loop ten times where it calculates an index from d0, loads a 32-bit value from a table at a0, clears a specific bit in that value, and stores it back in the table.
- `frag_movem_move_moveq_add_dbra_neg_rts`: Short code fragment that saves registers on the stack, then copies 127 to d1, then loads 0 into d0, then adds the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then negates d0, then restores saved registers from the stack, then returns.
- `perform_io_retry_loop`: Sets up an IORequest structure and calls a routine to perform IO, then checks the error byte and retries the operation up to two times if the error is zero.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `frag_movea_move_addi_dbra_rts`: Short code fragment that copies a location in the code to a0, then copies 2815 to d1, then copies an address to d0, then copies d0 to the memory at a0 (advancing a0), then adds 1 to d0, then loops back while counting down d1, then returns.
- `execute_io_request`: Configures an IORequest with a command, two shifted values from d0 and d1, and a pointer from a global, then calls a routine and returns the error byte.
- `execute_io_with_fallback`: Performs an IO operation with command 3, and if the error byte is zero, performs a second IO operation with command 4.
- `frag_moveq_movem_lea_move_bsr_rts`: Short code fragment that loads 10 into d0, then saves registers on the stack, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies 0 to the memory at an offset from a0, then calls another routine, then restores saved registers from the stack, then returns.
- `find_null_terminator`: Iterates through a null-terminated string in a0 and calls another routine when the end of the string is reached.
- `clear_byte_at_index`: Calls a routine and, if the result is non-negative, clears a single byte in a buffer at an offset derived from the result minus one.
- `frag_divu_move_bsr_swap`: Short code fragment that divides d0 by 10 (unsigned), then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then swaps the halves of d0.
- `frag_andi_cmpi_ble_addi_bra`: Short code fragment that masks d0 with 15, then compares d0 with 9, then branches if the comparison was less or equal, then adds 6 to d0, then adds 48 to d0, then jumps to another point in the code.
- `allocate_and_initialize_memory_3`: Allocates a memory block of size 11264 with a flag of 65537, stores the pointer in a global variable, calls another routine, and if successful, stores its result in a global variable, calls a third routine, stores a pointer in a global variable, calls a fourth routine, and if that fails, returns -1.
- `close_device_and_free_memory`: Closes a device, calls another routine, calls a third routine, and then frees 11264 bytes of memory starting at a specific address.
- `allocate_and_initialize_memory`: Allocates a memory block of size 64 with a flag of a fixed address, and if successful, writes the value 5 to offset 8 and the value from d0 to offset 14.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_bne_bsr_subq`: Short code fragment that copies a location in the code to d0, then branches if the last result was not zero, then copies an address to d0, then copies d1 to the stack, then copies a fixed memory address to d1, then calls another routine, then subtracts 1 from d1, then branches if the last result was not zero, then copies the top of the stack to d1.
- `update_global_with_logic`: Checks specific bits of d0 after a left shift, and if certain bit conditions are met, increments d0 and stores it in a global variable.
- `perform_multi_stage_initialization`: Calls two routines and branches if the zero flag is set; if not, it calls a third routine, sets d2 to 0, and calls a fourth routine.
- `rotate_and_test_bits_3`: Performs a loop eleven times that calls another routine, modifies a value, calls a third routine, sets bit 13, calls a fourth routine, and checks if the result of an XOR and bitwise AND operation against a global variable matches a condition before continuing the loop.
- `frag_movea_move_dbra_bsr_rts`: Short code fragment that copies a location in the code to a0, then copies 43690 to d1, then copies 6329 to d2, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d2, then calls another routine, then returns.
- `generate_data_table`: Runs a loop eleven times to write a sequence of bytes to a buffer, where the bytes are calculated from d2 and a routine call, including a special case that copies sixteen bytes from a global variable.
- `frag_move_subq_bne_rts`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `process_and_set_bits`: Iterates 500 times to load and store values from a table, then iterates 10 times to set bit 5 of a byte at a specific offset within a table structure.
- `rotate_and_test_bits`: Performs a loop sixteen times that swaps the high and low words of register d0, shifts the value left, and sets specific bits based on previous bit states.
- `allocate_memory_block_4`: Allocates a memory block of size 12724 with a flag of 65537, stores the pointer in a global variable, calls another routine to open a resource, and if successful, stores that resource in a global variable, calls a third routine, and if that returns a non-zero value, calls a fourth routine with two pointers.
- `free_memory_with_calls`: Calls a routine via a pointer, calls another routine, calls a third routine, frees 12724 bytes of memory, and returns -1.
- `wait_for_message_port`: Repeatedly calls a routine to wait for a port and then retrieves a message from that port until a message is successfully obtained.
- `allocate_memory_block`: Allocates a memory block of size 32768 and 65537 bytes, then if successful, sets a byte at offset 8 to 5, a long at offset 14 to the value in a1, and a word at offset 18 to 66.
- `call_free_mem_2`: Wrapper that calls the exec library function FreeMem and returns its result to the caller.
- `allocate_task_structure`: Allocates a memory block of size 34 and 65537 bytes, allocates a signal, and if the signal allocation succeeds, populates a structure with the signal, a byte at offset 8, a byte at offset 9 from the stack, the current task, and a linked list starting at offset 20.
- `free_memory_and_signal`: Sets a byte at offset 8 of a structure to -1, sets a global variable to -1, frees a signal using the value at offset 15 of the structure, and then frees the memory pointed to by the structure.
- `configure_dma_hardware`: Calls two routines, then writes various values to custom hardware registers including DSKLEN, DSKPTH, ADKCON, DSKSYNC, DMACON, and INTREQ, before calling two more routines.
- `copy_data_with_checks`: Checks a bit in a structure, then enters loops to copy bytes from a structure to a destination buffer based on signed word values, and finally updates two words in the structure at offsets 156 and 36.
- `setup_dma_with_conditional_logic`: Calls two routines, writes to DSKLEN, DSKPTH, and ADKCON, calls a third routine, and if d1 is not less than 60, writes to DMACON, INTREQ, and DSKLEN before calling two more routines.
- `wait_for_condition`: Decrements a counter starting at an address or checks a bit in a structure, and if a specific bit is set, updates two words in the structure at offsets 156 and 36 before returning.
- `save_super_state`: Calls a routine to get the processor super state, stores the result in a global variable, and then stores a modified version of the status register in another global variable.
- `call_user_state`: Library stub: loads its arguments and the exec library base, calls UserState and returns its result to the caller.
- `frag_tst_btst_beq_rts`: Short code fragment that tests a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_moveq_bclr_bsr_move_rts`: Short code fragment that loads 255 into d1, then clears bit 7 of d1, then calls another routine, then copies an address to d0, then calls another routine (2 times in a row), then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_lea_move_addq_bclr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies d1 to the memory at a0, then copies a location in the code to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to the memory at a0, then returns.
- `wait_for_cia_status_clear`: Polls a global mirroring the CIA-A port register for up to 50000 iterations, returning zero as soon as its status bit clears, or the remaining count if it never clears.
- `update_table_value_conditionally`: Calls a routine, checks a value, and if certain conditions are met, enters a loop that increments or decrements d4 until it matches a target value, then stores d4 in a table at an offset determined by d0.
- `frag_move_lsl_lea_movea_rts`: Short code fragment that copies a0 to the stack, then shifts d0 left by 1, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d1, then copies the top of the stack to a0, then returns.
- `poll_ciaa_button`: Polls bit 4 of the CIAA PRA register in a loop up to 85 times, and if the bit is set, clears a word in a table at an offset determined by a global variable and updates a global variable.
- `frag_moveq_bra_2`: Short code fragment that loads 1 into d2, then jumps to another point in the code.
- `modify_ciab_register`: Reads CIAB PRB, clears specific bits based on values in two global variables, and writes the modified byte back to CIAB PRB after performing a loop.
- `clear_ciab_bit`: Reads CIAB PRB, clears a bit at an offset determined by a global variable, and if a second global variable is non-zero, clears another bit before writing the result back to CIAB PRB.
- `frag_subq_bne_rts`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.

### KeyDiskMaker

- `initialize_and_validate_key_disk`: Initializes system libraries and stores their base addresses in global variables, then performs a series of checks on data retrieved via multiple routine calls to verify if a specific byte, when masked, matches a constant value.
- `execute_conditional_sequence_alt`: Calls a routine, and if the zero flag is clear, calls another routine twice, sets d2 to 79, and enters a loop that calls another routine and decrements d2 until it reaches -1.
- `frag_bsr_moveq_rts_2`: Short code fragment that calls another routine (2 times in a row), then loads 255 into d0, then returns.
- `initialize_key_disk_structure`: Clears a range of memory, initializes a data structure with specific constants, and copies a null-terminated string into a buffer within that structure.
- `clear_and_initialize_data_structures`: Clears a block of memory, fills a subsequent block with a fixed address, clears another block, sets two longwords in a structure, and calls two routines to store a result in a table.
- `populate_table_from_global`: Clears 256 longwords in a table, copies 60 words from a global variable into the table, calls another routine to store the result at offset 4 of the table, and calls a third routine with d1 set to 2.
- `calculate_sum_of_table`: Clears a long at a global offset, then iterates through a table of longs, adding each value to a running total, and returns the negation of the final sum.
- `modify_status_byte`: Changes a byte at an offset of 160 in a structure pointed to by a global variable, then clears d0 and returns.
- `frag_moveq_bra_3`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `clear_table_bits`: Runs a loop 11 times that calculates an index based on d0, reads a longword from a table at a0, clears a specific bit within that longword, and writes the result back to the table.
- `frag_movem_move_moveq_add_dbra_neg_rts_2`: Short code fragment that saves registers on the stack, then copies 127 to d1, then loads 0 into d0, then adds the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then negates d0, then restores saved registers from the stack, then returns.
- `perform_io_loop`: Performs a loop up to 3 times that sets up an IORequest with command 11 and specific parameters, calls a routine to execute the IO, and checks the error status; if the error is zero, it attempts command 2 and potentially calls another routine.
- `call_do_i_o_2`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `frag_movea_move_addi_dbra_rts_2`: Short code fragment that copies a location in the code to a0, then copies 2815 to d1, then copies an address to d0, then copies d0 to the memory at a0 (advancing a0), then adds 1 to d0, then loops back while counting down d1, then returns.
- `execute_io_request_2`: Sets up an IORequest with command 2 and specific data derived from d0 and d1, calls a routine to execute the IO, and returns the error byte.
- `execute_io_sequence`: Sets up an IORequest with command 3 and specific data, calls a routine to execute the IO, and if the error is zero, performs a second IO with command 4.
- `frag_moveq_movem_lea_move_bsr_rts_2`: Short code fragment that loads 10 into d0, then saves registers on the stack, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies 0 to the memory at an offset from a0, then calls another routine, then restores saved registers from the stack, then returns.
- `find_null_terminator_2`: Iterates through a null-terminated string in a0 and calls another routine when the end of the string is reached.
- `clear_byte_at_index_2`: Calls a routine and, if the result is non-negative, clears a byte at an offset determined by the result minus one in a structure pointed to by a value from the stack.
- `frag_divu_move_bsr_swap_2`: Short code fragment that divides d0 by 10 (unsigned), then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then swaps the halves of d0.
- `frag_andi_cmpi_ble_addi_bra_2`: Short code fragment that masks d0 with 15, then compares d0 with 9, then branches if the comparison was less or equal, then adds 6 to d0, then adds 48 to d0, then jumps to another point in the code.
- `initialize_disk_io_buffer`: Allocates a memory block of 11264 bytes, stores the pointer in a global variable, and calls another routine to initialize it.
- `release_resources`: Closes a device, calls another routine, calls a third routine, and frees 11264 bytes of memory starting at a specific address.
- `allocate_memory_block_2`: Calls a routine to allocate a memory block of size 65521 with flags 48, and if successful, writes the value 5 to offset 8 and the value from d0 to offset 14 of the new block.
- `call_free_mem_3`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_open_library_2`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_close_library_2`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `load_and_branch_d0`: Loads a longword from a table into d0, branches if it is non-zero, otherwise loads a constant into d0, pushes d1 to the stack, loads a byte from a memory address into d1, calls another routine, decrements d1, and loops if d1 is non-zero before popping d1 from the stack.
- `update_global_value`: Checks specific bits in d0 and, depending on the result, writes the value of d0 into a global variable or increments it and writes it to the global variable.
- `perform_multi_stage_initialization_alt`: Calls two routines and branches if the zero flag is set; if not, it calls a third routine, sets d2 to 0, and calls a fourth routine.
- `configure_custom_hardware_2`: Performs a loop eleven times that calls another routine, shifts a value left, reads from a table using the shifted value, calls a third routine, and checks if the result of an XOR and bitwise AND operation against a global variable matches a condition before continuing the loop.
- `frag_movea_move_dbra_bsr_rts_2`: Short code fragment that copies a location in the code to a0, then copies 43690 to d1, then copies 6329 to d2, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d2, then calls another routine, then returns.
- `generate_data_buffer`: Runs a loop 12 times that writes a sequence of bytes to a buffer, including values derived from a routine call, bytes from a table, and a sequence of 16 bytes from another table if the loop index is 6.
- `frag_move_subq_bne_rts_2`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `process_data_and_table`: Initializes a pointer from a table, performs a loop 500 times calling another routine and storing the result in a destination, then performs a second loop 11 times to load values from a table using a shifted index and store them at an offset of 6 from a pointer.
- `rotate_and_test_bits_2`: Swaps the high and low words of register d0, then performs a loop sixteen times that shifts the value left by two bits and sets bits in the result based on the carry and the state of the most significant bit from the previous iteration.
- `initialize_resource_and_task`: Allocates a memory block of size 13158, stores the pointer in a global variable, opens a resource, and if successful, calls another routine to allocate a task structure and a signal.
- `free_memory_and_call_exec`: Calls a routine using a pointer from a6, calls another routine, calls a third routine, sets d0 to 3174, calls another routine, and finally calls a library function using a pointer from a6 to free memory before returning -1.
- `wait_for_message`: Calls a routine to wait for a port, then calls another routine to retrieve a message from that port, and if the message is null, calls two more routines using the pointer from the port.
- `allocate_and_initialize_memory_2`: Calls a routine to allocate a memory block of size 86 and 65537, then if successful, sets a byte at offset 8 to 5, a longword at offset 14 to the value in a1, and a word at offset 18 to 66.
- `call_free_mem_4`: Wrapper that calls the exec library function FreeMem and returns its result to the caller.
- `allocate_task_structure_2`: Allocates a memory block of size 52, calls a routine to allocate a signal, and if successful, populates the block with the signal, a task pointer, and a linked list structure before returning the pointer.
- `free_memory_and_signal_2`: Sets a byte at offset 8 of a structure to 255, updates a global variable with an address, calls a routine to free a signal retrieved from offset 15, and calls a routine to free the memory block.
- `configure_custom_hardware`: Calls two routines, then writes several values to the custom hardware registers at offset a fixed address, including DSKLEN, DSKPTH, ADKCON, DSKSYNC, DMACON, and INTREQ, before calling two more routines.
- `process_data_buffer`: Loops through a buffer to copy bytes based on a value at offset 26, performs two separate decrementing loops, and writes values to offsets 156 and 36 of a structure.
- `setup_dma_and_hardware`: Calls two routines, writes values to DSKLEN, DSKPTH, and ADKCON at offset a fixed address, calls another routine, writes a constant to DSKLEN and INTREQ, writes a constant to two locations at offset a fixed address, and calls three more routines.
- `wait_for_bit_and_set_structure`: Decrements a counter starting at an address while checking bit 1 of a word at offset 30 of a structure, and if the bit is set, writes values to offsets 36 and 54 of that structure.
- `store_superstate`: Calls a routine to get a superstate, stores the result in a global variable, and then stores a value derived from the status register into another global variable.
- `call_user_state_2`: Library stub: loads its arguments and the exec library base, calls UserState and returns its result to the caller.
- `frag_tst_btst_beq_rts_2`: Short code fragment that tests a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_moveq_bclr_bsr_move_rts_2`: Short code fragment that loads 255 into d1, then clears bit 7 of d1, then calls another routine, then copies an address to d0, then calls another routine (2 times in a row), then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_lea_move_addq_bclr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies d1 to the memory at a0, then copies a location in the code to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to the memory at a0, then returns.
- `wait_for_cia_status_clear_2`: Polls a global mirroring the CIA-A port register for up to 50000 iterations, returning zero as soon as its status bit clears, or the remaining count if it never clears.
- `update_table_with_loop`: Calls a routine, performs a loop that increments or decrements d4 until it matches a value derived from d5, then stores d4 into a table at an offset calculated from a value in d0.
- `frag_move_lsl_lea_movea_rts_2`: Short code fragment that copies a0 to the stack, then shifts d0 left by 1, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d1, then copies the top of the stack to a0, then returns.
- `poll_ciaa_and_clear_table`: Loops up to 85 times checking bit 4 of the CIAA PRA register, and if set, calls another routine and eventually clears a word in a table based on a calculated offset.
- `frag_moveq_bra_4`: Short code fragment that loads 1 into d2, then jumps to another point in the code.
- `modify_ciab_register_2`: Reads a byte from the CIAB PRB register, performs bitwise operations to clear specific bits based on values in two global variables, and writes the result back to the register.
- `modify_cia_port`: Reads a byte from the CIAB_PRB register, performs bitwise operations using values from two constants, and writes the result back to the CIAB_PRB register.
- `frag_subq_bne_rts_2`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.

### boot

- `initialize_system_environment`: Opens a library, loads a segment into memory, creates a new process using that segment, and then closes the library.

### led

- `setup_stack_frame`: Performs a series of stack and register manipulations including a branch to an offset, a movem instruction, and an illegal instruction.

### music.dat

- `process_music_data`: Performs bitwise OR operations on values at memory locations pointed to by registers before encountering bad instruction data.

### qc

- `allocate_and_process_memory`: Calls a routine to open a library, stores the result, and then calls a routine to close it.
- `process_io_and_data`: Clears a byte at a specific address, checks a value in a global variable, and if it meets certain criteria, performs multiple stages of data processing involving division, swapping, and rotating values.
- `execute_fragment_setup`: Performs a branch to an offset, saves registers to the stack, and ends with an illegal instruction.
- `apply_obfuscated_xor`: Disables interrupts, retrieves a pointer from a table, updates the table, and performs an XOR operation on a longword at a location pointed to by a0 using a swapped, inverted value.
- `tiny_tst_rts`: Small routine of 2 instructions that tests d0, then returns.
- `accumulate_rotated_values`: Uses nested loops to read bytes from a buffer, add them to a running total, and rotate the result before storing it in a destination table.
- `calculate_and_store_split_2`: Performs a loop 128 times that adds a value from a pointer to a running total and rotates the result, then compares the total to a value from another pointer and calls another routine if they are not equal.
- `calculate_and_store_split`: Calls a routine, performs arithmetic including subtraction, logical shift right, division, and rotation on d0, calls three more routines, and stores -1 into a memory location pointed to by a table.
- `perform_io_request`: Sets up an IORequest structure with bit-shifted values and calls a system function to perform an I/O operation, then processes the error status.
- `frag_movem_movea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a1, then copies 9 to the memory at an offset from a1, then copies 0 to the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine, then copies a location in the code to a1, then copies the memory at an offset from a1 to d0, then restores saved registers from the stack, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 10 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `calculate_split_values`: Performs division and swap operations on a value in d0, calling another routine if certain conditions are met based on the quotient.
- `frag_move_andi_cmpi_blt_addi_bsr_rts`: Short code fragment that copies d0 to the stack, then masks d0 with 15, then compares d0 with 10, then branches if the comparison was less, then adds 7 to d0, then adds 48 to d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies 0 to the memory at an offset from a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_clr_bsr_move_andi_cmp_rts`: Short code fragment that clears the memory at a1, then calls another routine, then copies the memory at a1 to d0, then masks d0 with 223, then compares d0 with 89, then returns.
- `frag_move_bsr_movea_tst_rts`: Short code fragment that copies a1 to the stack, then calls another routine, then copies the top of the stack to a0, then calls another routine, then tests d0, then returns.
- `scan_null_terminated_string`: Iterates through a null-terminated string in a buffer and calls another routine once the end of the string is reached.
- `clear_byte_in_buffer`: Calls another routine and, if the return value is non-negative, clears a single byte in a buffer at an offset determined by the return value.
- `open_device_and_allocate`: Calls a routine, if successful stores a value in a table, calls another routine, if successful stores a pointer in a table, and finally calls a library function using a pointer from a6 to open a device.
- `frag_movea_jsr_bsr_moveq_rts`: Short code fragment that copies a location in the code to a1, then copies a fixed memory address to a6, then calls another routine, then copies a location in the code to a1, then calls another routine, then copies a location in the code to a1, then calls another routine, then loads 255 into d0, then returns.
- `allocate_memory_block_3`: Calls a library function to allocate 65537 bytes of memory and, if successful, sets a byte at offset 8 to 5 and stores a 32-bit value from the stack at offset 14.
- `call_free_mem_5`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_open_library_3`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `frag_bsr_beq_lea_move_movea_moveq_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies d0 to a1, then copies 31 to the memory at an offset from a1, then loads 255 into d0, then copies d0 to the memory at an offset from a1, then loads 255 into d0, then returns.
- `allocate_and_initialize_structure`: Calls a routine, if successful calls a library function to allocate memory, and if successful initializes a structure at the returned address with a byte, several pointers, and a constant.
- `frag_movea_bsr_moveq_movem_rts`: Short code fragment that copies a2 to a1, then calls another routine, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_move_movea_bsr_moveq_jsr_rts`: Short code fragment that copies a1 to the stack, then copies the memory at an offset from a1 to a1, then calls another routine, then copies the top of the stack to a1, then loads 68 into d0, then copies a fixed memory address to a6, then calls another routine, then returns.
- `allocate_structured_block`: Allocates 34 bytes of memory and a signal, then if both succeed, initializes a structure with a byte at offset 8, a byte at offset 9 from the stack, a byte at offset 14, a byte at offset 15, a pointer to the current task at offset 16, and a linked list starting at offset 20.
- `free_memory_and_signal_3`: Sets a byte at offset 8 of a structure to 255, updates a global variable with the value an address, calls a routine to free a signal retrieved from offset 15 of the structure, and calls another routine to free the memory pointed to by the structure.
- `call_close_library_3`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.

### serialno

- `verify_serial_data`: Calls a routine to open a library, stores the result, and then calls a routine to close it.
- `execute_obfuscated_sequence`: Branches to a different location, saves registers to a stack-based buffer, loads a value from a global variable into d0, and then executes an illegal instruction.
- `apply_obfuscated_xor_alt`: Disables interrupts, retrieves a pointer from a table, updates the table, and performs an XOR operation on a longword at a location pointed to by a0 using a swapped, inverted value.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_tst_beq_move_rts`: Short code fragment that loads 0 into d0, then tests the memory at a2, then branches if the last result was zero, then copies the memory at a2 (advancing a2) to d0, then returns.
- `frag_bsr_beq_cmp_tst_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then compares d0 with 32, then branches if the last result was zero, then tests the memory just below a2 (moving a2 down), then returns.
- `frag_move_movem_lea_bsr_rts`: Short code fragment that copies 10 to d0, then saves registers on the stack, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies 0 to the memory at an offset from a0, then calls another routine, then restores saved registers from the stack, then returns.
- `scan_null_terminated_string_2`: Iterates through a null-terminated string in a buffer and calls another routine when the end of the string is reached.
- `clear_bit_in_table`: Calls a routine and, if the result is non-negative, decrements the result and clears a byte at an offset within a table determined by the result.
- `frag_move_swap_bsr`: Short code fragment that copies d0 to the stack, then swaps the halves of d0, then calls another routine, then copies the top of the stack to d0.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 8, then calls another routine, then copies the top of the stack to d0.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then calls another routine, then copies the top of the stack to d0.
- `frag_andi_cmpi_blt_addi_bra`: Short code fragment that masks d0 with 15, then compares d0 with 10, then branches if the comparison was less, then adds 7 to d0, then adds 48 to d0, then jumps to another point in the code.
- `call_open_library_4`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_close_library_4`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.

### boot

- `initialize_system_environment_2`: Loads segments and manages library handles by calling system functions and storing a returned value in a global variable.

### endcli

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
