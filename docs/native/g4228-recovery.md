# Game 4228 (LEDStorm v2.0 0934): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04228). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1649522 top-level bytes in 53 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 119 raw-word lines |
| Functions named and described | pass, 871 of 871 named (0 author symbols), 871 of 871 described (609 by rule, 233 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1996 of 1996 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7529 of 7529 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 507279 |
| code | 29778 |
| data | 1112389 |
| padding | 76 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 1027 | 82 |
| KDM_EA | 1 | 889 | 61 |
| KeyDiskMaker | 1 | 894 | 61 |
| boot | 1 | 17 | 1 |
| led | 1 | 11 | 1 |
| music.dat | 1 | 182 | 2 |
| qc | 1 | 534 | 31 |
| serialno | 1 | 147 | 16 |
| boot | 1 | 17 | 1 |
| endcli | 2 | 154 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 421 | 352 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1742 | 108 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 268 | 31 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1070 | 85 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 139 | 35 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |

## Cases handled

- LEDStorm_v2.0_0934/LEDStorm_v2.0_0934.hdf: hard-disk image (AmigaDOS OFS, 1760 blocks): its filesystem parses and all 45 files in it are byte-identical to the extracted tree LEDStorm_v2.0_0934_hdf, which is recovered file by file; no block outside the filesystem holds data
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 212 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 351 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 157 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 536 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 16 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 4 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+displacement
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
- `frag_movea_adda_move_bsr_jmp`: Short code fragment that copies a location in the code to a4, then adds an address to a4, then copies a4 to the memory at an offset from a5 (2 times in a row), then adds an address to a4, then calls frag_move_addi_rts, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_tst_movem_rte`: Short code fragment that tests a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `init_two_minus2_words_and_pointer_fields`: Writes minus two as a longword at a3, advances a3, stores the new a3 into fields of a4 and a2, writes minus two again, clears a word at a4 offset 386, skips the return address and returns.
- `copy_node_offsets_to_a3_fields`: Reads two pointers from offsets four and eight of the structure at a1; if non-null, copies the longword at offset four of each pointed node into offsets 50 and 54 of a3, then pops the return address.
- `calculate_and_update_structure_fields`: Calculates a value using multiplication and division based on data from a table, stores the result in a structure at offset 198, and conditionally calls another routine to update specific bytes in a structure using values from a table and offsets.
- `frag_moveq_not_ror_cmp_beq_lea_move_rts`: Short code fragment that loads 0 into d4, then inverts d0, then rotates d0 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies a fixed memory address to the memory at a1, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `restore_interrupts_and_return`: Tests the low byte of d0; if nonzero, pops saved registers from the stack, writes a word to the INTENA register at a fixed address to restore interrupt state, then pushes a trap frame with vector 5 and an address from a global table before returning.
- `wait_for_vposr_change`: Compares a byte from a global variable with a byte from the custom chip vertical position register in a loop, then clears bit 5 of the CIAA control register A and returns.
- `compute_scaled_time_into_a2_offset`: Loads a pointer from pc-relative memory, multiplies its first longword by 1440, adds the second, scales by 60, adds the third divided by 50, stores the result at offset 198 of a2 and restores registers.
- `process_disk_command_status`: Reads a byte from offset 67 of the structure in a3 as an index, clears the status byte at offset 31 of the structure in a1, then checks bit 1 at offset 64 of a3; if set it stores 29 into the status byte and calls another routine.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `execute_recursive_bit_manipulation`: Clears a bit at an offset from a3, and if it was set, sets bit 1 of offset 64 of a3 and calls itself in a loop while incrementing offset 294 of a3.
- `toggle_flag_bit_and_increment_counter`: Reads a byte at offset 67 of the structure in a3, clears the corresponding bit in a global byte at 989, and if that bit was previously set it sets bit 1 at offset 64 of a3, increments a word counter at offset 126 of a3, calls another routine, then clears bit 1 again and increments the counter once more before returning.
- `frag_movem_movea_clr_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then clears d0, then copies 32768 to d1, then calls another routine, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `call_set_s_r`: Library stub: loads its arguments and the exec library base, calls SetSR and returns its result to the caller.
- `frag_move_bra_2`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_3`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `branch_to_subroutine`: Loads a value into a2 and calls a routine via a pointer in a2, then branches to another location if d0 is non-zero.
- `frag_lea_jsr_movea_jmp`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `wait_for_dos_message`: Calls a routine to find a task, builds a stack frame containing a string and several zeroed values, calls a routine via a pointer in a6, and performs a loop that iterates through a table to update values.
- `frag_bsr_move_lsr_bne_bra`: Short code fragment that calls frag_move_lsl_rts, then copies d7 to d0, then calls frag_move_lsl_rts_2, then copies d7 to d1, then copies the memory at an offset from a4 to d2, then calls process_buffer_and_copy, then shifts d0 right by 2, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_move_moveq_bra`: Short code fragment that calls frag_move_lsl_rts, then copies d7 to d0, then calls frag_tst_beq_movea_move_moveq_not_jsr_j, then loads 255 into d0, then jumps to another point in the code.
- `send_message_and_dispatch_reply`: Calls two helper routines to prepare parameters, then invokes a buffer-copy routine with d7 as input.
- `frag_move_bsr_moveq_not_bra`: Short code fragment that copies d7 to d0, then calls frag_tst_beq_movea_move_moveq_not_jsr_j, then loads 0 into d0, then loads 39 into d1, then inverts d1, then jumps to another point in the code.
- `transfer_memory_blocks`: Calls another routine, then performs a series of memory copies between buffers pointed to by a0 and a1, using a loop that decrements a counter in d0.
- `frag_movea_move_jsr_moveq_bra`: Short code fragment that copies d2 to a1, then copies the memory at a1 to d0, then calls wait_for_dos_message, then loads 0 into d0, then loads 103 into d1, then jumps to another point in the code.
- `execute_sequence_of_calls`: Calls three different routines and then branches to a previous location if d0 is not zero after the third call.
- `copy_data_with_loop`: Calls two different routines and then enters a loop that copies bytes from a source to a destination while incrementing a pointer and checking a condition.
- `copy_block_and_decode_swap_bytes`: Calls two helper fragments to compute addresses, then checks if a result in a0 is zero.
- `copy_bytes_until_null_byte`: Pushes zero on the stack, calls a routine at offset 120 from a2 with the stack pointer in a0 and d7 in a1, then adds 4 to the stack pointer.
- `frag_bsr_movea_jsr_lea_bra`: Short code fragment that calls another routine, then copies d7 to a0, then calls another routine, then copies d7 to a1, then loads the address of the memory at an offset from a1 into a0, then calls wait_for_dos_message, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_and_copy_data`: Initializes a memory block starting at d7 with several constant longwords, then enters a loop that searches for a specific byte, copies bytes to a new location, and calls another routine if certain conditions are met.
- `extract_filename_directory_portion`: Calls a helper routine, then checks the result flag and whether a pointer at offset 4 of d7 is null.
- `frag_moveq_bra_6`: Short code fragment that loads 0 into d0, then loads 0 into d1, then jumps to another point in the code.
- `read_file_data_chunk`: Loads a file handle structure from offset 20 of a4, reads the current position at offset 20 and end-of-file marker at offset 148 of that handle, clamps the requested size at offset 28 of a4 to the remaining bytes available, advances the position pointer, then calls a read function via offset 76 of the library in a2 with the byte count, source offset, file data pointer, and destination buffer from offset 24 of a4.
- `update_accumulator_value`: Adds a value from a structure in a4 to a value at offset 20 of a structure in a0, updates offset 20 of that structure, and calls another routine if the result exceeds a threshold.
- `frag_moveq_bra_5`: Short code fragment that loads 254 into d2, then jumps to another point in the code.
- `update_status_from_calls`: Calls three different routines, and if d0 is not zero after the third call, calls another routine and stores the resulting d0 into a memory offset of 36 from a pointer in d7.
- `loop_library_calls`: Calls three different routines, and if d0 is not zero, calls another routine and then a library call before branching back to the start of this routine.
- `manage_structure_offsets`: Calls another routine and then performs conditional arithmetic on values at offsets 24 and 28 of a structure in a4, potentially updating offset 20 of a structure in a0.
- `frag_movea_move_beq_bmi_add_bra`: Short code fragment that copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d1, then branches if the last result was zero, then branches if the last result was negative, then adds the memory at an offset from a0 to d2, then jumps to another point in the code.
- `frag_add_cmp_bhi_move_moveq_bra`: Short code fragment that adds the memory at an offset from a0 to d2, then compares d2 with the memory at an offset from a0, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a0 to d0, then copies d2 to the memory at an offset from a0, then loads 0 into d1, then jumps to another point in the code.
- `frag_moveq_not_bra`: Short code fragment that loads 255 into d0, then loads 36 into d1, then inverts d1, then jumps to another point in the code.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_2`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_3`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `decode_and_swap_bytes`: Decrements a counter in d0 based on a byte from a0, swaps bytes in a sequence, and writes a byte to a location relative to a0 before returning.
- `process_buffer_and_copy`: Calls another routine, then performs a library call with a modified value in d1, and if d0 is not zero, calls another routine, copies four longwords from registers to a memory location starting at a pointer incremented by 4, and then performs a series of library calls and branches.
- `frag_tst_beq_movea_move_moveq_not_jsr_j`: Short code fragment that tests d0, then branches if the last result was zero, then copies d0 to a1, then copies the memory at an offset from a1 to the stack, then loads 3 into d0, then inverts d0, then calls another routine, then copies the top of the stack to a1, then copies the memory just below a1 (moving a1 down) to d0, then jumps to another point in the code.
- `perform_string_search_and_copy`: Searches for a specific byte sequence within a buffer, and if found, performs a complex series of memory copies and byte manipulations involving multiple structures.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `frag_add_movea_cmpi_bne_move_bra`: Short code fragment that adds d0 to d0 (2 times in a row), then copies d0 to a0, then compares the memory at a0 with 3, then branches if the last result was not zero, then adds d1 to d1 (2 times in a row), then copies d1 to d7, then jumps to another point in the code.
- `frag_tst_btst_bne_bra`: Short code fragment that tests a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_tst_btst_bne_rts`: Short code fragment that tests a fixed memory address (2 times in a row), then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then returns.
- `frag_move_moveq_bsr_addq_rts`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then copies 65535 to d3, then adds 4 to the top of the stack, then returns.
- `frag_move_cmp_beq_dbra_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then loops back while counting down d0, then returns.
- `skip_d2_pointer_chain_and_advance`: Loads d7 into a1, decrements d2 and, while non-negative, follows the pointer at (a1) and doubles it twice, then adds four to a1 and returns.
- `initialize_global_constants`: Clears d4 through d7, writes four specific longword constants to a table, clears a longword at a fifth location, and calls three routines.
- `process_nested_loops_2`: Calculates several values based on memory contents and constants, then enters a loop that adds a value to a memory buffer and performs bitwise checks to determine whether to continue or exit.
- `update_memory_blocks`: Calculates a range based on a value in d0, enters a loop that calls a routine via a pointer in a6, and updates values in a memory buffer at a1 using an offset from a2.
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
- `multiply_wide_values`: Performs a 32-bit multiplication of two 16-bit values in d1 and d2 using partial-product arithmetic with swap and muls, then zeroes the high word of the result by overwriting d3 with zero before adding it to d0.

### qc

- `allocate_and_process_memory`: Calls a routine to open a library, stores the result, and then calls a routine to close it.
- `process_io_and_data`: Clears a byte at a specific address, checks a value in a global variable, and if it meets certain criteria, performs multiple stages of data processing involving division, swapping, and rotating values.
- `execute_fragment_setup`: Performs a branch to an offset, saves registers to the stack, and ends with an illegal instruction.
- `install_xor_handler_and_patch`: Stores addresses of an XOR routine and a test-and-return stub into two global function pointers, then modifies the return address on the stack by adding 2 and setting bits 0-2 of the status byte.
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
- `install_xor_alt_handler_patch`: Stores addresses of an alternate XOR routine and an empty stub into two global function pointers, then adjusts the stack return address by adding 2 and setting bits 0-2 of the status byte.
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
- `dispatch_gosub_via_dispatch_table`: Computes a dispatch address from a1 plus offset 4 shifted right by 2, stores it at the start of the structure in a1, then makes three indirect calls through a5 with different command codes (76, 60, and 64) and argument registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_24`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_26`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_27`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_28`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_29`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_30`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_31`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_32`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_33`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_34`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_35`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_36`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_37`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_38`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_39`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_40`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_41`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_42`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_43`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_44`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_45`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_46`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_47`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_48`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_49`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_50`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_51`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_52`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_53`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_54`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_55`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_56`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_57`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_58`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_59`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `undecodable_bytes_60`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_61`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_62`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_63`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_64`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_65`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_66`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_67`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_68`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_69`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_70`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_71`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_72`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_73`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_74`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_75`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_76`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_77`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_78`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_79`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_80`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_81`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_82`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_83`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_84`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_85`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_86`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_87`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_88`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_89`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_90`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_91`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_92`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_93`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_94`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_95`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_96`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_97`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_98`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_99`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_100`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_101`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_102`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_103`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_104`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_105`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_106`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_107`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_108`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_109`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_110`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_111`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_112`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_113`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_114`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_115`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_116`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_117`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_118`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_119`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_120`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_121`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_122`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_123`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_124`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_125`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_126`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_127`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_128`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_129`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_130`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_131`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_132`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_133`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_134`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_135`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_136`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_137`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_138`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_139`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_140`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_141`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_142`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_143`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_144`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_145`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_146`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_147`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_148`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_149`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_150`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_151`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_152`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_153`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_154`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_155`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_156`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_157`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_158`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_159`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_160`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_161`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_162`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_163`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_164`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_165`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_166`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_167`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_168`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_169`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_170`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_171`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_172`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_173`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_174`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_175`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_176`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_177`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_178`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_179`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_180`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_181`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_182`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_183`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_184`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_185`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_186`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_187`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_188`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_189`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_190`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_191`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_192`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_193`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_194`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_195`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_196`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_197`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_198`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_199`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_200`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_201`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_202`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_203`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_204`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_205`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_206`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_207`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_208`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_209`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_210`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_211`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_212`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_213`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_214`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_215`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_216`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_217`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_218`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_219`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_220`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_221`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_222`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_223`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_224`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_225`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_226`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_227`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_228`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_229`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_230`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_231`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_232`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_233`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_234`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_235`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_236`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_237`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_238`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_239`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_240`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_241`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_242`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_243`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_244`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_245`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_246`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_247`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_248`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_249`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_250`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_251`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_252`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_253`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_254`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_255`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_256`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_257`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_258`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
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
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_moveq_bra_7`: Short code fragment that loads 237 into d0, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 2 into d0, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 238 into d0, then jumps to another point in the code.
- `frag_moveq_bra_10`: Short code fragment that loads 239 into d0, then jumps to another point in the code.
- `frag_moveq_bra_11`: Short code fragment that loads 240 into d0, then jumps to another point in the code.
- `frag_moveq_bra_12`: Short code fragment that loads 241 into d0, then jumps to another point in the code.
- `frag_moveq_bra_13`: Short code fragment that loads 242 into d0, then jumps to another point in the code.
- `frag_moveq_bra_14`: Short code fragment that loads 243 into d0, then jumps to another point in the code.
- `frag_moveq_bra_15`: Short code fragment that loads 244 into d0, then jumps to another point in the code.
- `frag_moveq_bra_16`: Short code fragment that loads 113 into d0, then jumps to another point in the code.
- `frag_moveq_bra_17`: Short code fragment that loads 109 into d0, then jumps to another point in the code.
- `frag_moveq_bra_18`: Short code fragment that loads 245 into d0, then jumps to another point in the code.
- `frag_moveq_bra_19`: Short code fragment that loads 246 into d0, then jumps to another point in the code.
- `frag_moveq_bra_20`: Short code fragment that loads 247 into d0, then jumps to another point in the code.
- `frag_moveq_bra_21`: Short code fragment that loads 248 into d0, then jumps to another point in the code.
- `frag_moveq_bra_22`: Short code fragment that loads 253 into d0, then jumps to another point in the code.
- `frag_moveq_bra_23`: Short code fragment that loads 93 into d0, then jumps to another point in the code.
- `frag_moveq_bra_24`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_nop_bra_2`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_nop_bra_3`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `increment_word_at_offset`: Adds one to the 16-bit value at offset 32 from the base pointer in A6, then returns.
- `jump_vector_entry_58`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_59`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_60`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_61`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `dispatch_through_jump_table`: Contains a single unconditional indirect jump through an absolute address at a fixed address in chip RAM. The remaining instructions after the jump are unreachable alternate entry points that each push a different string address onto the stack and branch to a common handler.
- `frag_subq_pea_bra`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_subq_pea_bra_move_lea_rts`: Short code fragment that subtracts 8 from a7, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then copies a5 to the memory at an offset from a7, then loads the address of a location in the code into a5, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `calls_external_subroutine`: Calls an external routine via a library dispatch mechanism, then returns to its caller.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_system_and_process_entries`: Opens the exec library, allocates memory, initializes CIAA port A registers for joystick input, sets hardware colors at COLOR00 through COLOR19, then iterates over structure entries calling helper routines to validate and resolve each one.
- `iterate_structures_calling_handler`: Loads a base pointer from a global variable into a0 and a count from another global, decrements the count by 4, reads a byte at offset 12 of the current structure to index into a jump table at a fixed address, then calls the function found there with d0 and a0 on the stack.
- `frag_move_asl_lea_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then calls another routine, then returns.
- `frag_tst_beq_subi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 8 from the memory at an offset from a0, then returns.
- `frag_cmpi_beq_move_cmp_bgt_jsr_rts`: Short code fragment that compares the memory at an offset from a0 with 3, then branches if the last result was zero, then copies a fixed memory address to d0, then compares d0 with the memory at an offset from a0, then branches if the comparison was greater, then calls another routine, then returns.
- `frag_tst_beq_cmpi_blt_subq_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a0 with 65504, then branches if the comparison was less, then subtracts 4 from the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then returns.
- `clear_and_validate_sprite_offset_word`: Clears the word at offset 4 of the structure in a0, then tests the low nibble and sign bit of the word at offset 2; if either condition is met it branches away.
- `adjust_offset_by_negated_value`: Reads a global word, negates it, shifts right by 1, ORs with 4, and subtracts the result from the word at offset 2 of the structure in a0.
- `toggle_flag_on_pointer_condition`: Tests the word at offset 2 of the structure in a0 for negative and exits if so, then tests bit 0 at offset 14.
- `frag_add_movea_tst_beq_eori_rts`: Short code fragment that adds d0 to the memory at an offset from a0, then copies the memory at an offset from a0 to a1, then tests the memory at an offset from a1, then branches if the last result was zero, then exclusive-ors 1 into the memory at an offset from a0, then returns.
- `frag_move_neg_add_rts`: Short code fragment that copies a fixed memory address to d0, then negates d0, then adds d0 to the memory at an offset from a0, then returns.
- `check_type_byte_against_values`: Tests the word at offset 2 of the structure in a0 for negative and exits if so, then loads a pointer from offset 46 into a1.
- `frag_move_rts_2`: Short code fragment that copies 20 to the memory at an offset from a0, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
- `copy_word_fields_with_offset`: Reads two words from offsets 0 and 2 of the structure in a0, stores the first word to offset 464, adds 16 to it and stores the result to offsets 232 and 696.
- `copy_template_to_structure_entry`: Loads a pointer from a global variable into a0 and checks that byte at offset 12 is zero.
- `check_entry_against_whitelist`: Sets a result flag to one, then looks up an entry in a pointer table indexed by a global word value scaled by four and adds a base address from a global variable to obtain the resolved address.
- `frag_tst_bne_movea_cmpi_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then compares the memory at a1 with 1, then branches if the last result was not zero, then copies 7 to the memory at an offset from a0, then returns.
- `copy_table_entries_to_structure`: Tests the word at offset 10 of the structure in a0 for zero and exits if so.
- `set_field_when_conditions_met`: Loads a global pointer into a1 and tests byte 13 of the structure in a0, branching away if nonzero.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_move_cmpi_bgt_rts`: Short code fragment that copies 12 to a fixed memory address, then compares a fixed memory address with an address, then branches if the comparison was greater, then copies an address to a fixed memory address, then returns.
- `frag_move_subi_addi_cmpa_bne_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a0, then subtracts 6 from the memory at an offset from a0, then adds 28 to the memory at an offset from a0, then compares a0 with a fixed memory address, then branches if the last result was not zero, then adds 10 to the memory at an offset from a0, then returns.
- `frag_cmpa_bne_addi_rts`: Short code fragment that compares a0 with a fixed memory address, then branches if the last result was not zero, then adds 20 to the memory at an offset from a0, then returns.
- `set_state_byte_under_conditions`: Tests a global word for nonzero and exits if so, then loads a global pointer into a1 and tests byte 13 of that structure, exiting if nonzero.
- `frag_move_bsr_cmpi_blt_jsr_rts`: Short code fragment that copies an address to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then calls another routine (2 times in a row), then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then copies 1 to d0, then calls another routine, then returns.
- `cycle_state_from_input_bits`: Tests bit 7 of a global byte and exits if set, then tests another bit selected by a global byte value against the same byte.
- `frag_move_addi_rts_3`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds 16 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_tst_bne_cmpi_beq_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then compares the memory at an offset from a1 with 4, then branches if the last result was zero, then copies 1 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `process_bit_flag_and_copy_word_rows`: Tests bit 15 of a global flag word; if clear it exits, otherwise it clears that bit.
- `loop_calling_handler_with_counter`: Tests a global word; if zero it exits.
- `frag_bsr_cmpi_blt_rts`: Short code fragment that calls another routine, then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then calls another routine, then returns.
- `frag_tst_bne_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `store_byte_and_set_bit_flags`: Stores a byte from the structure in a6 into the buffer pointed to by a4, then ORs constants 30 and 34 into d0 four times.
- `frag_jsr_cmpi_blt_move_rts`: Short code fragment that calls another routine (3 times in a row), then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then copies 1 to d0, then calls another routine, then returns.
- `frag_tst_bmi_movea_beq_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then copies the memory at an offset from a0 to a1, then tests the memory at a1, then branches if the last result was zero, then copies 15 to the memory at an offset from a0, then returns.
- `frag_tst_beq_jsr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine (3 times in a row), then returns.
- `frag_jsr_cmpi_blt_move_rts_2`: Short code fragment that calls another routine (3 times in a row), then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then copies 1 to d0, then calls another routine, then returns.
- `frag_move_addi_rts_4`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds 16 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_tst_beq_jsr_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine (3 times in a row), then returns.
- `frag_jsr_cmpi_blt_move_rts_3`: Short code fragment that calls another routine (4 times in a row), then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then copies 1 to d0, then calls another routine, then returns.
- `frag_move_lsr_andi_asl_lea_addq_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then shifts d0 right by 2, then masks d0 with 3, then shifts d0 left by 3, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to the memory at an offset from a0 (2 times in a row), then adds 1 to the memory at an offset from a0, then returns.
- `frag_tst_bmi_movea_beq_move_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then copies the memory at an offset from a0 to a1, then tests the memory at a1, then branches if the last result was zero, then copies 15 to the memory at an offset from a0, then returns.
- `frag_move_addi_rts_5`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds 16 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `validate_led_entry_and_trigger`: Loops over a count of entries, dereferencing each through a base pointer table and calling a helper routine to resolve it, then checks two 16-bit fields at offsets zero and two of the resolved structure: the field at offset two must be between zero and 199 inclusive, the field at offset zero must be non-negative and less than 208.
- `configure_blitter_and_set_pointers`: Writes to Blitter control registers (BLTCON0, BLTCON1, BLTCMOD, BLTDMOD, BLTBMOD, BLTAMOD) setting mode word 36 and a source address of 4042.
- `or_combine_source_rows_into_targets`: Loops d0+1 times, each iteration dereferencing a pointer from a1 (offset by a global base), then ORs four 32-bit words at offsets 0, 64, 128, and 192 from that source into two destination buffers pointed to by globals in a2 and a3.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `compute_aligned_address_from_offsets`: Shifts d1 right by 3 and zero-extends into a2 as a base address.
- `frag_movea_move_bsr_adda_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to d0, then calls another routine, then adds 562 to a0, then loops back while counting down d0, then returns.
- `compute_offset_into_data_table`: Reads a word from offset 0 of a0, shifts right by 4, and decrements if nonzero.
- `initialize_structure_array_entries`: First loop clears 9184 bytes (one per entry) starting from a global pointer.
- `frag_move_clr_rts_2`: Short code fragment that copies 0 to the memory at an offset from a0, then copies 65504 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `frag_move_jsr_adda_dbra_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 562 to a0, then loops back while counting down d0, then copies the top of the stack to a0, then returns.
- `frag_lea_movea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies a fixed memory address to d0, then copies a1 to the memory at a0 (advancing a0), then adds 562 to a1, then loops back while counting down d0, then copies a fixed memory address to a fixed memory address, then returns.
- `frag_movea_move_subi_cmpi_beq_adda_dbra`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to d0, then subtracts 8 from d0, then compares the memory at an offset from a0 with 0, then branches if the last result was zero, then adds 562 to a0, then loops back while counting down d0, then copies 1 to d0, then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a0, then clears d0, then returns.
- `fetch_entry_from_indexed_table`: Reads a byte at offset 18 of a0, masks with 63, multiplies by 4 to index into the longword array at offset 26.
- `frag_btst_beq_andi_bra`: Short code fragment that tests bit 6 of the memory at an offset from a0, then branches if the last result was zero, then masks the memory at an offset from a0 with 192, then jumps to another point in the code.
- `frag_btst_beq_rts`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `copy_shift_and_repeat_block_loop`: Loads a destination from a global and a source from another global, sets an outer counter to 40, then calls a setup routine.
- `copy_block_forward_by_offset`: Copies 15 longwords (60 bytes) from the address in a1 to the address in a1 plus 256, using post-increment moves.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1) (4 times in a row), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `shift_words_right_with_carry`: Loops 15 times over a 16-byte block pointed to by a1, shifting four pairs of words right by 2, 4, 6, and 8 bits respectively, using rotate-right-with-extend on the second word of each pair to chain carries.
- `decrement_counter_with_sentinel_check`: Tests that a global word at offset 6792 is zero and that a byte at offset 46 of a structure pointed to by a global pointer equals 4, then stores the value 32788 into that global word.
- `reset_state_and_set_timer`: Checks that a word at offset 8 of a structure is zero, a global word at offset 6792 is zero, and a byte at offset 46 of the structure equals 2.
- `frag_tst_bne_movea_cmpi_move_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a1, then compares the memory at a1 with 7, then branches if the last result was not zero, then copies an address to a fixed memory address, then copies 10 to a fixed memory address, then returns.
- `set_flag_and_sentinel_value`: Tests that two consecutive global words are both zero, then loads a pointer from a global address and checks that the byte at offset 46 of the pointed-to structure equals 3.
- `clamp_counter_when_state_matches`: Checks that a global word at offset 6792 is zero and that a global counter at offset 6712 is not greater than -4.
- `frag_tst_bne_movea_cmpi_move_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a1, then compares the memory at a1 with 1, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_tst_beq_clr_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then calls another routine (2 times in a row), then clears a fixed memory address, then returns.
- `run_frame_update_loop`: Checks that a global byte equals 1, exiting otherwise.
- `dispatch_main_game_loop_tick`: A large handler invoked from outside static flow that iterates over structure arrays through a base-pointer table, validates LED entries, toggles countdown state based on button bits, writes word values into a hardware display buffer clamped to 63 entries, ticks a countdown with interval checks, and calls initialization subroutines in sequence.
- `toggle_countdown_on_button_bits`: Tests bit 2 of a global byte; if set it toggles bit 1 of another global byte and exits unless that becomes zero, then either loads 36 into a global longword or decrements it.
- `call_init_sequence_in_loop`: Sets d0 to 49, pushes it on the stack, then calls ten subroutines in sequence: two external routines, one at a fixed address, and seven local subroutines.
- `frag_movea_bsr_cmpi_bne_rts`: Short code fragment that copies a fixed memory address to a0, then calls another routine, then copies a fixed memory address to a0, then compares the memory at an offset from a0 with 3, then branches if the last result was not zero, then calls another routine, then returns.
- `iterate_structures_with_subcalls`: Loads a count from a global variable, subtracts 3 to get the loop bound, and loads a structure pointer from another global.
- `dispatch_through_indexed_jump_table`: Reads a byte at offset 12 of a1, multiplies by 4, and selects one of two global jump tables based on whether the byte at offset 12 of a0 equals 3.
- `frag_addi_move_sub_beq_cmp_bls_bhi_clr`: Short code fragment that adds 1 to d1, then copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a1 from d0, then branches if the last result was zero, then compares d0 with 12, then branches if the comparison was lower or same (unsigned), then compares d0 with 65520, then branches if the comparison was higher (unsigned), then clears d1, then returns.
- `frag_addi_move_sub_beq_cmp_bls_bhi_clr_2`: Short code fragment that adds 1 to d1, then copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a1 from d0, then branches if the last result was zero, then compares d0 with 18, then branches if the comparison was lower or same (unsigned), then compares d0 with 65518, then branches if the comparison was higher (unsigned), then clears d1, then returns.
- `tick_countdown_with_interval_check`: Tests that a global word at offset 6806 is zero and another at offset 6788 is nonzero, then increments the counter at offset 6790.
- `write_word_values_to_display_buffer`: Reads a global index, clamps it to 63, then loops writing the word at offset 32 of a source table to four positions in a hardware display buffer spaced 40 bytes apart.
- `write_values_to_triple_display_buffer`: Reads a global value, subtracts 16383, negates, and shifts right by 12 bits to derive an index.
- `initialize_display_and_loop_frames`: Copies two global addresses into display buffer pointers, calls a setup routine, then sets a global longword to 1 and a byte to 1.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_display_for_state_one`: Checks that a global longword equals 1, then calls a sequence of subroutines: sets a global word to 32, loads two different data addresses into a0 and passes each to separate copy routines, stores two pointer values into fixed memory locations, calls additional processing subroutines, and finally clears a global longword.
- `initialize_display_for_state_three_twenty`: Checks that a global longword equals 320, then calls a sequence of subroutines: sets a global word to 32, loads two different data addresses into a0 and passes each to separate copy routines, stores two pointer values into fixed memory locations, calls additional processing subroutines, and finally clears a global longword.
- `initialize_display_for_state_six_forty`: Checks that a global longword equals 640, then calls a sequence of subroutines: sets a global word to 32, loads two different data addresses into a0 and passes each to separate copy routines, stores two pointer values into fixed memory locations, calls additional processing subroutines, and finally clears a global longword.
- `copy_and_clear_display_bitmaps`: Calls three setup routines, then copies word data from a source buffer into a display buffer using nested loops: an inner loop of 15 iterations copying words at offsets 0, 32, 64 and 96 spaced 40 bytes apart in the destination, a middle loop of 19 iterations advancing the source by 128 and destination by 2, and an outer loop of 11 iterations advancing the destination by 640.
- `copy_words_and_compute_offsets`: Loops 199 times over an outer iteration, each time copying three consecutive words from a source pointer into three display-buffer positions spaced 8960 bytes apart.
- `frag_clr_move_roxl_roxr_dbra_rts`: Short code fragment that clears d2, then copies 15 to d4, then rotates d3 left through the extend flag by 1, then rotates d2 right through the extend flag by 1, then loops back while counting down d4, then returns.
- `write_display_rows_and_call_subroutines`: Copies words from a source table into a display buffer at offsets 0, 8960 and 17920 for 5 rows spaced 40 bytes apart, with an outer loop of 199 iterations advancing the destination by 40.
- `dispatch_indexed_function_call`: Reads a global index, multiplies it by 4, uses it to fetch a longword address from a table, loads that address into a0, and jumps to the routine at that address via an indirect jsr.
- `frag_tst_bne_move_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address, then calls another routine, then returns.
- `setup_display_and_clear_buffer`: Calls a sequence of subroutines without any guard check: stores two pointer values from globals into fixed memory addresses, sets a global word to 1, loads an address into a0 for a copy routine, clears d0 and calls another subroutine, then loads a second address into a0 and calls a final processing routine.
- `copy_words_to_display_buffer_rows`: Loads a source pointer from a global variable and a base address from another global, adds d0 to the base.
- `apply_mask_to_display_planes`: Loads a pointer from a global variable into a0, computes an iteration count from a global word by adding 1, shifting left by 2, subtracting 1, and masking to 8 bits.
- `apply_byte_mask_to_display_planes`: Reads two words from a0, calls a subroutine with them, adds a global offset to the result in a2, then loops 7 times reading a byte from a table and OR-ing it into two display-plane positions while AND-ing its bitwise complement into two other plane positions spaced 8960 bytes apart.
- `frag_movea_asl_lea_adda_rts`: Short code fragment that copies d1 to a2, then shifts d2 left by 2, then loads the address of a fixed memory address into a1, then adds an indexed entry from a1 to a2, then returns.
- `initialize_amiga_display_hardware`: Waits until the vertical blank flag at DDFSTRT reads 255, then programs BPLCON0, BPLCON1, DDFSTRT, DDFSTRT, DIWSTOP, DIWSTRT, and DMACON registers to configure the Amiga display.
- `copy_data_during_vertical_blank`: Waits until the vertical blank flag reads 255, then disables DMA by writing to DMACON and sets DIWSTRT. It copies 7 longwords from a global source pointer to the address in a0, then copies 599 longwords from a0 to the same global source pointer.
- `frag_btst_bne_rte`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was not zero, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns from the exception.
- `handle_blitter_interrupt_and_sprites`: An interrupt handler that saves registers, enables DMA via the DMACON register, loads eight sprite high-word position pointers from global variables into the SPRxPTH hardware registers, writes a word to the BPLCON0 display control register, increments a global frame counter, and calls three subroutines including one that polls fire buttons before restoring all registers and returning with rte.
- `poll_fire_buttons_update_flags`: Calls another routine twice, passing the two joystick data registers as source pointers and two global bytes as destination buffers.
- `decode_word_flags_into_byte`: Clears a byte and sets its bits from tests on a 16-bit word: two bits from an XOR of shifted values, one bit from bit nine and one from bit one.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_clr_movea_jsr_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then clears d0, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `initialize_and_dispatch_subsystems`: Calls an external initialization routine, then sequentially invokes nine subroutines via bsr to set up various subsystems, each passing different constants or memory addresses as arguments.
- `clear_mode_and_load_display_data`: Calls an external initialization routine, clears a global word at a fixed address to zero, then calls four subroutines in sequence.
- `set_mode_one_load_display_data`: Calls an external initialization routine, stores the value 1 into a global word at a fixed address, then calls three subroutines in sequence.
- `set_mode_two_load_display_data`: Calls an external initialization routine, stores the value 2 into a global word at a fixed address, then calls three subroutines in sequence.
- `set_mode_three_load_display_data`: Calls an external initialization routine, stores the value 3 into a global word at a fixed address, then calls three subroutines in sequence.
- `set_mode_four_load_display_data`: Calls an external initialization routine, stores the value 4 into a global word at a fixed address, then calls four subroutines in sequence.
- `set_mode_five_load_display_data`: Calls an external initialization routine, stores the value 5 into a global word at a fixed address, then calls three subroutines in sequence.
- `set_mode_six_load_display_data`: Calls an external initialization routine, stores the value 6 into a global word at a fixed address, then calls four subroutines in sequence.
- `set_mode_seven_load_display_data`: Calls an external initialization routine, stores the value 7 into a global word at a fixed address, then calls four subroutines in sequence.
- `initialize_and_set_global_flag`: Calls an external routine, stores the value 8 into a global word, then branches to three subroutines in sequence.
- `frag_move_bsr_rts`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then copies 640 to d3, then calls another routine (2 times in a row), then returns.
- `initialize_subsystems_and_call_entry`: Reads a global index, doubles it, fetches a longword from a table, then calls three subroutines in sequence passing that value.
- `frag_move_asl_lea_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d1, then calls another routine, then copies a fixed memory address to d2, then copies 26112 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then copies 11008 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_addi_rts`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then adds 10496 to d2, then copies 28160 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_addi_rts_2`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then adds 35840 to d2, then copies 8192 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_addi_rts_3`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then adds 43776 to d2, then copies 3072 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_addi_rts_4`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then adds 43776 to d2, then copies 11264 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_addi_rts_5`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then adds 43776 to d2, then copies 8448 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_addi_rts_6`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then adds 52224 to d2, then copies 2560 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then copies 32768 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then copies 12000 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_rts_5`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then copies 7200 to d3, then calls another routine (2 times in a row), then returns.
- `initialize_subsystems_and_dispatch`: Loads a fixed address into d1 and calls three subroutines in sequence.
- `frag_move_bsr_rts_6`: Short code fragment that copies an address to d1, then calls another routine, then copies a fixed memory address to d2, then copies 85000 to d3, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_rts_7`: Short code fragment that copies an address to d2, then copies 32 to d3, then calls another routine, then returns.
- `frag_move_bsr_rts_8`: Short code fragment that copies an address to d2, then copies 34 to d3, then calls another routine, then returns.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_clear_display_buffers`: Copies 198 blocks of 40 bytes each from a source buffer to the display buffer at offsets 0, 8960, and 17920 using a loop with dbra.
- `mask_display_buffer_with_pattern`: Calls another routine to set up state, then uses four nested loops (8, 19, 12, and 15 iterations) to copy words from a source buffer into the display buffer at offsets 0, 8960, 17920, and 26880, ANDing each word with a mask value read from a pattern table.
- `apply_mask_to_display_buffer`: Calls another routine to set up state, then uses four nested loops (8, 19, 12, and 15 iterations) to AND words in the display buffer at offsets 0, 8960, 17920, and 26880 with a mask value read from a pattern table, without copying from a separate source.
- `or_combine_longword_rows`: Reads four longwords at offsets 0, 64, 128, and 192 from a source buffer, ORs them together into a single longword, and stores the result to a destination buffer.
- `interleave_word_data_between_buffers`: Copies words from a source buffer to a display buffer in an interleaved pattern: words at offsets 0, 4, 8, and 12 go to offsets 0, 2, 4, and 6, while words at offsets 2, 6, 10, and 14 go to offsets 8, 10, 12, and 14.
- `scatter_words_to_bitplane_layout`: Copies words from a source buffer into the display buffer at offsets 0, 32, 64, and 96 within each 152-byte block, advancing by 2 bytes per word across 15 iterations.
- `compare_and_advance_index`: Loads a byte from a table indexed by a global longword counter and compares it against a global byte value.
- `copy_longs_to_bitplane_offsets`: Copies longwords from a source buffer at offsets 0, 64, 128, and 192 into the display buffer at offsets 0, 8960, 17920, and 26880 across 15 iterations per group.
- `frag_cmpi_bne_beq_rts`: Short code fragment that compares a fixed memory address with 80, then branches if the last result was not zero, then compares a fixed memory address with 80, then branches if the last result was zero, then compares a fixed memory address with 80, then branches if the last result was not zero, then compares a fixed memory address with 80, then branches if the last result was zero, then returns.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares a fixed memory address with 89, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_tst_bne_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `dispatch_negative_opcode_handler`: Clears two global bytes, calls a raster-wait routine, then tests the byte at a0; if non-negative it branches to another routine.
- `toggle_flag_and_call_handler`: Complements a global byte with an exclusive-or against 255 and tests it; if zero, pushes a0, stores the constant 64 into another global byte, loads its address into a0, calls an external routine, pops a0, decrements a counter at a global address by 1, and branches back to an earlier point in the caller.
- `store_byte_and_check_terminator`: Pushes a0 onto the stack, stores the byte at (a0) into a global variable, and calls an external routine with that global as its argument.
- `initialize_audio_dma_state`: Clears 256 bytes starting at a global buffer, reads an index from a global variable, loads audio playback parameters from a table indexed by that value into global state variables, and conditionally sets additional pointers and flags based on whether the mode byte equals 4.
- `frag_asl_lea_move_rts`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a fixed memory address, then copies an address to a fixed memory address, then copies 255 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then returns.
- `run_four_sprite_update_passes`: Writes 32896 to the INTENA register to enable interrupts, clears a global byte, loads three base pointers into a6, a5 and a4, then loops four times: each iteration computes d5 as twice d6 and d4 as twice d5, calls a sprite update subroutine, increments d6, and repeats until d6 equals 4.
- `copy_word_and_update_dma_register`: Calls a helper subroutine, then copies a word from one indexed pointer to another and advances the source by 2.
- `frag_movea_move_rts`: Short code fragment that copies an indexed entry from a5 to a1, then copies d0 to the memory at a1, then returns.
- `frag_andi_movea_move_rts`: Short code fragment that masks d0 with 255, then copies an indexed entry from a5 to a1, then copies d0 to the memory at a1, then returns.
- `frag_move_bsr_rts_9`: Short code fragment that copies 60 to d0, then calls another routine, then copies 500 to d0, then calls another routine, then returns.
- `update_fragment_entity_state`: Updates one entity's state by reading its opcode byte from a bytecode stream in a0, dispatching through a jump table for negative opcodes, and processing movement, animation timers, position clamping, and DMA register writes.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then copies a0 to an indexed entry from a6, then jumps to another point in the code.
- `frag_subq_beq_movea_bra`: Short code fragment that subtracts 1 from an indexed entry from a6, then branches if the last result was zero, then copies an indexed entry from a6 to a0, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears an indexed entry from a6, then copies an indexed entry from a4 to a fixed memory address, then jumps to another point in the code.
- `frag_move_btst_beq_addq_movea_bra`: Short code fragment that copies a0 to d0, then tests bit 0 of d0, then branches if the last result was zero, then adds 1 to a0, then copies the memory at a0 (advancing a0) to a1, then copies an indexed entry from a6 to a2, then copies a0 to the memory at a2 (advancing a2), then copies a2 to an indexed entry from a6, then copies a1 to a0, then jumps to another point in the code.
- `frag_move_btst_beq_addq_movea_bra_2`: Short code fragment that copies a0 to d0, then tests bit 0 of d0, then branches if the last result was zero, then adds 1 to a0, then copies the memory at a0 (advancing a0) to a0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies an indexed entry from a6 to a1, then copies the memory just below a1 (moving a1 down) to a0, then copies a1 to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `parse_packed_byte_fields_from_stream`: Reads bytes from the buffer in a0 and unpacks them into structure fields indexed by a6 and d6: shifts the first byte right by 4, multiplies by 4, stores at offset -60; masks the next byte with 15, multiplies by 4, stores at offset 112; shifts the following byte right by 4 into offset 104; masks the next byte with 15 into offset 108; and copies one more byte into offset -64.
- `frag_move_bra_8`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6 (3 times in a row), then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6 (4 times in a row), then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies 255 to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bne_bra`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_bra_13`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_14`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_15`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `parse_opcode_and_resolve_pointer`: Reads a byte from a0, stores it at offset -4 of the structure, shifts it left by 2, and loads a global word into d1.
- `frag_clr_move_bsr_bra`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to an indexed entry from a6, then calls another routine, then jumps to another point in the code.
- `clear_piece_state`: Copies one state byte to another, clears a second state byte and sets a third to seven.
- `copy_words_to_four_planes`: Copies words from a source buffer in a0 into four destination buffers spaced 8960 bytes apart (offsets 0, 8960, 17920, and 26880 relative to a1), iterating 400 times.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `process_character_glyph_data`: Calls another routine to fetch a byte; if negative, looks up a handler in a jump table and calls it, then loops back.
- `frag_adda_move_rts`: Short code fragment that adds 1 to a0, then copies the memory at a0 (advancing a0) to a fixed memory address (2 times in a row), then returns.
- `frag_move_adda_rts`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then adds 2 to a0, then returns.
- `frag_move_adda_rts_2`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then adds 2 to a0, then returns.
- `frag_move_adda_rts_3`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then adds 2 to a0, then returns.
- `count_negative_bytes_in_buffer`: Walks forward through a byte buffer starting at a0, counting each byte that has the sign bit set (negative) into d0, and advancing an extra byte past each negative one.
- `compute_plane_addresses`: Computes two buffer addresses from a global index, a table entry selected by that index, and two base offsets, storing them in global variables.
- `store_values_and_loop_nibble_conversion`: Clears two global words, stores the low and high bytes of d0 into globals at offsets plus 1 and plus 3, saves d1 to a global longword, and sets a flag byte to 1.
- `frag_clr_move_bra_2`: Short code fragment that clears a fixed memory address, then copies the memory at a0 (advancing a0) to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `process_nibble_data_until_marker`: Loops by calling a pointer-computation subroutine, extracting the high nibble from (a0) via right-shift by 4, processing it with two subroutines, incrementing a global counter, then repeating for the low nibble masked with 15.
- `compute_indexed_buffer_pointers`: Reads two global words, shifts one left by 5 bits, adds an element from a lookup table to form an index, then adds that index to two base pointers stored in globals, placing the results into a1 and a2 before returning.
- `frag_cmpi_beq`: Short code fragment that compares the memory at an offset from a0 with 255, then branches if the last result was zero.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests d0, then branches if the last result was not zero, then copies 344 to d0, then jumps to another point in the code.
- `frag_move_lea_ext_subi_asl_andi_movea_a`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a3, then sign-extends d0, then copies an indexed entry from a3 to d0, then subtracts 48 from d0, then shifts d0 left by 3, then masks d0 with 255, then copies a fixed memory address to a3, then adds d0 to a3, then returns.
- `frag_movem_move_adda_dbra_rts`: Short code fragment that saves registers on the stack, then copies 7 to d0, then copies the memory at a3 to the memory at an offset from a1, then copies the memory at a3 to the memory at an offset from a2, then adds 40 to a1, then adds 40 to a2, then adds 1 to a3, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `copy_display_list_blocks`: Calls another routine, then loads two global pointers as source and destination.
- `frag_movea_move_movem_adda_dbra_rts`: Short code fragment that copies a fixed memory address to a6, then copies 199 to d6, then copies several registers to or from memory (5 times in a row), then adds 40 to a6, then loops back while counting down d6, then returns.
- `frag_movea_move_movem_adda_dbra_rts_2`: Short code fragment that copies a fixed memory address to a6, then copies 199 to d6, then copies several registers to or from memory (5 times in a row), then adds 40 to a6, then loops back while counting down d6, then returns.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then copies 599 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_lea_movem_rts`: Short code fragment that copies the memory at a0 to a fixed memory address (4 times in a row), then loads the address of a fixed memory address into a1, then copies several registers to or from memory (2 times in a row), then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `populate_coprocessor_word_pairs`: Loads a pointer from a global address into a0, stores a base address from a global into another global variable, then writes four pairs of 16-bit words at offsets 2 through 30 of the structure pointed to by a0.
- `frag_move_andi_addi_asl_roxl_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 72, then adds 56 to d0, then shifts d0 left by 2, then rotates  left through the extend flag by a fixed memory address (2 times in a row), then copies a fixed memory address to a fixed memory address, then copies the top of the stack to d0, then returns.
- `fill_memory_with_repeated_pattern`: Calls another routine twice, then loops 48 times (3 outer by 16 inner).
- `frag_move_andi_tst_beq_subi_rts`: Short code fragment that copies the memory at a0 to d2, then masks d2 with 15, then tests d2, then branches if the last result was zero, then subtracts 1 from the memory at a0, then returns.
- `frag_move_andi_tst_beq_subi_rts_2`: Short code fragment that copies the memory at a0 to d2, then masks d2 with 240, then tests d2, then branches if the last result was zero, then subtracts 16 from the memory at a0, then returns.
- `frag_move_andi_tst_beq_subi_rts_3`: Short code fragment that copies the memory at a0 to d2, then masks d2 with 3840, then tests d2, then branches if the last result was zero, then subtracts 256 from the memory at a0, then returns.
- `increment_nibble_loop`: Executes a loop that repeatedly calls another routine based on values in d0 and d1, while using two pointers in a0 and a1.
- `frag_move_andi_cmp_beq_addi_rts`: Short code fragment that copies the memory at a0 to d2, then masks d2 with 15, then copies the memory at a1 to d3, then masks d3 with 15, then compares d3 with d2, then branches if the last result was zero, then adds 1 to the memory at a1, then returns.
- `frag_move_andi_cmp_beq_addi_rts_2`: Short code fragment that copies the memory at a0 to d2, then masks d2 with 240, then copies the memory at a1 to d3, then masks d3 with 240, then compares d3 with d2, then branches if the last result was zero, then adds 16 to the memory at a1, then returns.
- `frag_move_andi_cmp_beq_addi_rts_3`: Short code fragment that copies the memory at a0 to d2, then masks d2 with 3840, then copies the memory at a1 to d3, then masks d3 with 3840, then compares d3 with d2, then branches if the last result was zero, then adds 256 to the memory at a1, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 36 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies 36 to a fixed memory address, then copies 4042 to a fixed memory address, then clears a fixed memory address, then returns.
- `blit_four_bitplane_chunks`: Combines d0 and d1 into a blt size word, enables DMA via DMACON, then loops 4 times setting BLTAPTH, BLTBPTH, BLTCPTH, and BLTDPTH to addresses derived from a1 and a3.
- `blt_copy_with_modulo_setup`: Writes d2 into BLTAMOD and BLTBPTH, sets BLTCON0 to 2544 and clears BLTCON1, then enables DMA. It loops 4 times writing a0 as BLTDPTH and a1 as BLTSIZE destination, calling another routine each pass, advancing both a0 and a1 by 8960, then disables DMA.
- `wait_for_bit`: Performs a busy loop that waits until a specific bit in a global variable is cleared.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `unreached_code_gap_fragment`: A block of 22 instructions located in a gap between known code regions, not reached by any caller or jump target in the executable.
- `open_dos_library_and_setup`: Calls FindTask to get the current task, builds a DOS name string on the stack, calls OldOpenLibrary to open dos.library, then navigates through the returned library structure.
- `dispatch_message_by_type`: Calls two library routines through offsets from the exec base using a5 as argument, retrieves a message port pointer, reads a 32-bit value from offset 8 of that structure into d2, loads a jump table entry, compares it with d2, and if equal performs an indexed jump via jmp to dispatch the correct handler.
- `frag_move_movea_jsr_bra`: Short code fragment that copies d0 to the memory at an offset from a4, then copies the memory at an offset from a4 to a0, then copies the memory at a4 to a1, then copies a5 to the memory at an offset from a4, then calls another routine, then jumps to another point in the code.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_library_and_allocate_buffer`: Opens a library by name from a global pointer table, stores the returned handle in a global variable, then calls FindLibrary on a separate library name string and saves the result in d3.
