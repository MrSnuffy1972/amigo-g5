# Game 5019 (Running Man, The (1989)(Grandslam)[0382]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05019). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9587541 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 16 raw-word lines |
| Functions named and described | pass, 239 of 239 named (0 author symbols), 239 of 239 described (87 by rule, 133 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3082 of 3082 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7141 of 7142 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3996209 |
| code | 25924 |
| data | 5556184 |
| padding | 8 |
| unused | 9216 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).adf:bootblock | 1 | 267 | 24 |
| Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf#adf:bootblock | 1 | 267 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6272 | 181 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 336 | 10 |

## Cases handled

- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted; T1.0-79.1: Unformatted*)
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted; T1.0-79.1: Unformatted*)
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-rs-m1500): 2863 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 219 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 call target
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- `set_cia_port_b_wait` (bootblock): Writes an inverted combination of a shared selector and a fixed mask to the CIA port B register. Kind: disk hardware/timing check. Pass path: the branch at an address (bne.b an address).
- `frag_move_or_not_bchg_bsr_lea_subq_rts` (bootblock): Short code fragment that copies 137 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then subtracts 1 from the memory at a0, then returns. Kind: disk hardware/register check. Pass path: sub_01FE (bra.b an address).
- `frag_move_or_not_bchg_bsr_lea_addi_rts` (bootblock): Short code fragment that copies 139 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns. Kind: disk hardware/register integrity check. Pass path: bsr.w an address.
- `initialize_dma_and_load_data` (bootblock): Sets a value in a custom chip register, calculates a bit-shifted value to store in a local variable, calls another routine, and then performs a series of checks and hardware register writes including setting a DMA path and sync value. Kind: track/data integrity check with checksum validation. Pass path: return 0.
- `initialize_hardware_and_load_data` (bootblock): Sets hardware registers for the custom chips, waits for an interrupt bit to be set, copies a block of data using a loop, and then verifies a checksum by summing values in a block. Kind: checksum and data integrity check. Pass path: the loop continues to the disk loading/sync phase after the checksum `sVar3 == *psVar6` matches.
- `set_cia_port_b_wait_2` (bootblock): Writes an inverted combination of a shared selector and a fixed mask to the CIA port B register. Kind: hardware timing/wait state check. Pass path: the branch at an address (bne.b an address) which skips the failure/trap logic.
- `frag_move_or_not_bchg_bsr_lea_subq_rts_2` (bootblock): Short code fragment that copies 137 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then subtracts 1 from the memory at a0, then returns. Kind: disk hardware/status check. Pass path: the instruction immediately following the call (the routine returns normally).
- `frag_move_or_not_bchg_bsr_lea_addi_rts_2` (bootblock): Short code fragment that copies 139 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns. Kind: disk hardware/register integrity check. Pass path: bsr.w an address.
- `initialize_dma_and_load_data_2` (bootblock): Sets a value in a custom chip register, calculates a bit-shifted value to store in a local variable, calls another routine, and then performs a series of checks and hardware register writes including setting a DMA path and sync value. Kind: track/checksum check. Pass path: return 0.
- `initialize_hardware_and_copy_data` (bootblock): Sets values in the custom chip registers, waits for an interrupt bit, copies a block of data from a table using nested loops, calls another routine, and performs a summation check on a data block before returning. Kind: checksum and track validation. Pass path: The loop continues to the disk read/sync phase if the checksum matches (sVar3 == *psVar6), otherwise it returns 0..

## Functions


### Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).adf:bootblock

- `load_address_and_trap_2`: Loads the address of a constant into a0, stores that address in a global variable, and then calls a trap.
- `frag_move_lea_moveq_dbra_jmp`: Short code fragment that copies 9984 to the status register, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then loads 16 into d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_move_dbra_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then copies 255 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_boot_memory`: Clears twelve 32-bit words starting at a global address using a loop, then copies twelve 32-bit words from a source table to a destination starting at a fixed address using a loop.
- `combine_alternating_bits`: Combines two word streams into a destination block using a bit mask of 21845, processing data in a loop until a counter reaches zero.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then copies 32770 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_lea_move_btst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 48 to the memory at a0, then copies 11 to the memory at an offset from a0, then copies 137 to the memory at an offset from a0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was zero, then copies 136 to the memory at an offset from a0, then returns.
- `set_cia_port_b_wait`: Writes an inverted combination of a shared selector and a fixed mask to the CIA port B register.
- `frag_move_or_not_bchg_bsr_lea_subq_rts`: Short code fragment that copies 137 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then subtracts 1 from the memory at a0, then returns.
- `frag_move_or_not_bchg_bsr_lea_addi_rts`: Short code fragment that copies 139 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns.
- `frag_move_andi_beq_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 16, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `initialize_dma_and_load_data`: Sets a value in a custom chip register, calculates a bit-shifted value to store in a local variable, calls another routine, and then performs a series of checks and hardware register writes including setting a DMA path and sync value.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_hardware_and_load_data`: Sets hardware registers for the custom chips, waits for an interrupt bit to be set, copies a block of data using a loop, and then verifies a checksum by summing values in a block.
- `tiny_addq_moveq_rts`: Small routine of 3 instructions that adds 4 to a7, then loads 0 into d0, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `compare_case_insensitive_strings`: Compares two strings by checking if characters are within a specific range and masking them, returning 1 if a null terminator is reached and the strings match, otherwise returning the value in d1.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_boot_sequence`: Checks a global variable and performs a loop that writes alternating bit-inverted values to a custom color register, otherwise it checks a pointer, calls a routine, and if a specific condition is met, calculates two values using division and remainder and updates global variables.
- `calculate_and_store_boot_parameters`: Divides a value from a pointer in a1 by 6014, stores the result plus two in offset 12 of a6, stores the remainder of that division swapped into offset 20 of a6, copies a value from offset 4 of a1 to a6, calls another routine, and sets offset 8 of a6 to 1 before returning.
- `frag_move_not_dbra_rts`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_clr_move_bra`: Short code fragment that clears a fixed memory address, then copies 4095 to a fixed memory address, then jumps to another point in the code.
- `increment_and_fetch_boot_byte`: Decrements a value at offset 8 of a6 and checks if it is non-zero, compares offset 20 of a6 to 6014, increments offset 12 of a6 and calls another routine, then clears offset 20 of a6 and fetches a byte from a table using a value from offset 20 of a6 before returning.

### Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf#adf:bootblock

- `load_address_and_trap_3`: Loads the address of a constant into a0, stores that address in a global variable, and then calls a trap.
- `copy_memory_and_jump`: Disables interrupts, copies 16 words from a table at an offset from the program counter to the address in a0, and then jumps to the address stored in a0.
- `frag_lea_move_dbra_jmp_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 255 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_boot_data_and_load`: Clears a small table in memory and then copies a block of data from a source to a destination using a loop.
- `combine_alternating_bits_2`: Combines two word streams into a destination block using a bit mask of 21845, processing data in a loop until a counter reaches zero.
- `frag_move_andi_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then copies 32770 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `wait_for_cia_bit`: Writes values to CIA hardware registers and then polls a bit in a CIA register, writing a different value to a CIA register if the bit is set before returning.
- `set_cia_port_b_wait_2`: Writes an inverted combination of a shared selector and a fixed mask to the CIA port B register.
- `frag_move_or_not_bchg_bsr_lea_subq_rts_2`: Short code fragment that copies 137 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then subtracts 1 from the memory at a0, then returns.
- `frag_move_or_not_bchg_bsr_lea_addi_rts_2`: Short code fragment that copies 139 to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then flips bit 0 of d0, then copies d0 to a fixed memory address, then calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns.
- `frag_move_andi_beq_bsr_bra_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 16, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_lea_clr_rts_2`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `initialize_dma_and_load_data_2`: Sets a value in a custom chip register, calculates a bit-shifted value to store in a local variable, calls another routine, and then performs a series of checks and hardware register writes including setting a DMA path and sync value.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_hardware_and_copy_data`: Sets values in the custom chip registers, waits for an interrupt bit, copies a block of data from a table using nested loops, calls another routine, and performs a summation check on a data block before returning.
- `tiny_addq_moveq_rts_2`: Small routine of 3 instructions that adds 4 to a7, then loads 0 into d0, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `compare_case_insensitive_strings_2`: Compares two strings by checking if characters are within a specific range and masking them, returning 1 if a null terminator is reached and the strings match, otherwise returning the value in d1.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_boot_sequence_alt`: Checks a global variable and performs a loop that writes alternating bit-inverted values to a custom color register, otherwise it checks a pointer, calls a routine, and if a specific condition is met, calculates two values using division and remainder and updates global variables.
- `calculate_and_store_boot_parameters_alt`: Divides a value from a pointer in a1 by 6014, stores the result plus two in offset 12 of a6, stores the remainder of that division swapped into offset 20 of a6, copies a value from offset 4 of a1 to a6, calls another routine, and sets offset 8 of a6 to 1 before returning.
- `frag_move_not_dbra_rts_2`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_clr_move_bra_2`: Short code fragment that clears a fixed memory address, then copies 4095 to a fixed memory address, then jumps to another point in the code.
- `increment_and_fetch_boot_byte_alt`: Decrements a value at offset 8 of a6 and checks if it is non-zero, compares offset 20 of a6 to 6014, increments offset 12 of a6 and calls another routine, then clears offset 20 of a6 and fetches a byte from a table using a value from offset 20 of a6 before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_data_structure`: Calculates a value based on a parameter, stores it in a structure, and then enters a loop to clear eight 16-bit words at an offset within that structure.
- `calculate_aligned_size_and_call`: Takes a value from a stack parameter, adds 15, performs a logical shift right by 3, masks the result to ensure it is even, calls a subroutine with a second parameter, and then calls another routine using the result of the first call as an argument.
- `calculate_scaled_value`: Calculates a value by adding 15 to a 32-bit word from a structure, performing a logical shift right by 3, masking the result with a bitmask, and then calls another routine with the result and a second value from the structure.
- `clear_word_array`: Clears a series of 16-bit words in an array, where the number of words to clear is determined by a parameter divided by two.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `process_nested_calls`: Creates a stack frame, calls another routine, and then performs a sequence of calls to a routine using various parameters derived from the stack and registers, finally clearing a value in a local variable and branching.
- `process_list_with_interrupt`: Executes a loop that calls a software interrupt, adds a value from a structure to a memory location pointed to by another value in that structure, and increments a counter until it reaches a limit, then calls another routine.
- `iterate_and_call_routines`: Loops through a table of pointers, calling two different routines for each entry, and updates a global index while checking against a global limit.
- `clear_memory_after_trap`: Calls a trap and, if the result is not negative one, clears a block of memory with a size derived from a parameter.
- `execute_trap_with_args`: Pushes a pointer to the stack, calls a trap, and returns with a value from the stack.
- `execute_trap_with_two`: Saves all registers to the stack, executes a software interrupt with d1 set to 2, and restores all registers before returning.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt with d1 set to 4, and restores all registers before returning.
- `load_address_and_trap`: Loads a pointer from a local variable into a0, loads a value from a local variable into d0, and calls a trap with d1 set to 5.
- `execute_trap_with_parameter`: Loads a 32-bit value from the stack into d0, saves all registers to the stack, executes a software interrupt with d1 set to 6, and restores all registers before returning.
- `multiply_and_trap`: Loads a pointer into a0, performs an unsigned 16-bit by 32-bit multiplication using a local variable, and calls a trap with d1 set to 7.
- `execute_trap_only`: Calls a trap with d1 set to 9.
- `load_halfword_and_trap`: Loads a 16-bit value from a local variable into d0 and calls a trap with d1 set to 10.
- `execute_trap_only_2`: Calls a trap with d1 set to 11.
- `clear_dma_registers`: Sets bit 5 of the DMACON register, then loops eight times to clear two 16-bit words at offsets 324 and 326 of a table indexed by a local counter.
- `reset_interrupt_and_enable_dma`: Disables all interrupts by writing to the interrupt enable register, clears the interrupt request register by toggling the highest bit, and enables DMA channels 1 and 2.
- `frag_jsr_move_tst_bne_bra`: Short code fragment that calls another routine, then copies 384 to a fixed memory address, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_addq_tst_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_resource_and_execute_callbacks`: Initializes hardware registers for DMA and interrupts, then performs a sequence of resource loading and data expansion operations.
- `frag_link_move_clr_moveq_bra`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then clears a fixed memory address (2 times in a row), then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 10, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_2`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 5, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_3`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 6, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_table_and_globals`: Enters a loop that clears memory at a fixed address using an offset derived from a value in d4, increments d4 until it reaches 5, then clears two specific 32-bit global variables.
- `clear_memory_table`: Clears a table of 18 words starting at a fixed address using a loop, then clears three specific 16-bit global variables and returns.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_4`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 11, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_loop`: Clears 10 words at a fixed address using a loop, then clears the register d4 and branches to another routine.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_5`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 14, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_and_reset`: Clears 20 words at a fixed address using a loop, then clears a specific 16-bit global variable and branches to another routine.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_6`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 31, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_7`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 8, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_8`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 3, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_and_reset_two`: Clears 5 words at a fixed address using a loop, then clears two specific 16-bit global variables and branches to another routine.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_9`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 26, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_four_words_in_a_table`: Clears four words in a table starting at a fixed address using a loop, then clears a long word in a global variable and returns.
- `test_callback_status`: Pushes four constants onto the stack, calls a routine, and if the result is non-zero, repeats the process with a different constant in the third position and returns 1, otherwise it returns 0.
- `test_two_conditions`: Calls another routine with four parameters and stores the result in a global variable; if the result is non-zero, it calls the same routine again, stores that second result in a different global variable, and returns one if both calls succeed, otherwise it returns zero.
- `process_resource_data`: Checks a global pointer and calls another routine if it is non-zero, otherwise it calls a second routine and returns.
- `parse_resource_structure`: Calls a routine with a pointer and a value, then parses a structure by updating various offsets with results from several subroutine calls, including setting a custom DMA controller register and a custom coprocessor register.
- `unpack_long_words`: Reads four 32-bit long words from a table starting at an offset of 8 from a pointer stored in a global variable, then splits each long word into two 16-bit words and stores them into consecutive 16-bit slots in a destination buffer.
- `unpack_long_values`: Reads five 32-bit words from a source table starting at an offset of 8 from a pointer, then splits each word into two 16-bit components and stores them into a destination table at a specific offset.
- `copy_word_pairs_from_stack`: Copies three 32-bit values from a source pointer provided on the stack to a destination pointer provided on the stack by splitting them into 16-bit words.
- `execute_multiple_callbacks`: Calls a routine seven times with different constant arguments and a pointer to a global variable, then returns 1.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `execute_callback_loop`: Calls another routine, then enters a loop that pushes three 16-bit values onto the stack, calls another routine, and either clears a byte in a structure or calls a routine to perform a calculation based on a bitmask and a scaled index.
- `iterate_and_execute_callbacks`: Calculates a scaled value from a structure, then enters a loop that checks a bitmask against a byte in a structure and calls two different routines if certain conditions are met.
- `frag_link_pea_jsr_addq_move_bne_moveq_u`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_movea_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_pea_move_jsr_addq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `call_external_routine`: Pushes two longwords onto the stack, calls another routine, and then either clears a value in a local variable or returns.
- `execute_trap_and_update`: Computes a value by adding 15 to a 16-bit word, performing an arithmetic shift right by 3, and masking, then calls a routine with a pointer and a constant, updates a structure member, and calls another routine if the result is not zero.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `traverse_and_call_structure`: Checks if a pointer in a structure is non-zero, and if so, calls another routine using a value from that pointer and then calls another routine with the pointer and a constant.
- `expand_and_copy_data`: Calls a routine with a pointer and a constant, then either performs a series of 32-bit multiplications and calls a routine to update a structure, or copies several 16-bit and 8-bit values from one structure to another.
- `process_callback_list`: Iterates through a list of pointers, calling a routine with a pointer from the list, then calling another routine with a pointer, a 16-bit value from offset 10, and a 16-bit value from offset 8, and finally calling a third routine with the pointer and a constant value of 20.
- `clear_field_after_call`: Checks if a value at an offset of a structure is non-zero, and if so, calls another routine using values from that structure and then clears the value at the offset.
- `copy_and_call_library`: Calls a routine at a specific address, stores a 16-bit value, and then copies a 16-bit word from a memory location to another location before branching.
- `copy_memory_block`: Copies a block of 16-bit words from one memory location to another using a loop, where the count is determined by a value in a global variable.
- `frag_link_tst_bne_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_link_pea_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `recursively_process_nested_data`: Iterates through a list of pointers, and for each non-zero pointer, iterates through five 16-bit values to call another routine if a value is non-zero, then calls another routine with the pointer and a constant before clearing the pointer.
- `allocate_audio_packet`: Calls another routine with two constants, stores the result in a local variable, and if the result is non-zero, calls a third routine and returns.
- `update_structure_from_trap`: Calls a routine with a constant, and if the result is non-zero, updates a structure with the result and copies 16-bit words from another structure into specific offsets, otherwise it calls another routine and returns 0.
- `copy_and_shift_structure_data`: Copies a 16-bit word from offset 6 of one structure to offset 6 of another, shifts a 16-bit value from offset 14 of the current structure right by 1 and stores it at offset 4 of another structure, then copies a 16-bit word from offset 8 of the first structure to offset 8 of the second structure before branching to another routine.
- `iterate_and_clear_pointers`: Loops through a list of pointers, and if a pointer and its target are both non-zero, calls another routine with the target and a scaled size, then calls another routine with the pointer and a constant before clearing the pointer and advancing the list.
- `frag_link_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_lea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_lea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49280 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 128 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `update_state_and_manage_buffers`: Sets a bit in the interrupt request register and performs different operations based on bits in a global variable, including copying sixteen words from a table into a destination buffer, performing word-swaps on four 32-bit values from a table, resetting a counter, or rotating a sequence of words in a buffer using a loop.
- `update_state_and_manage_buffers_2`: Manages hardware interrupts and DMA, then performs conditional data operations based on bits in a global variable: it either copies a large block of words from a source table to a destination buffer, copies five 32-bit words from a table into a destination, or performs a circular buffer rotation by shifting a sequence of words and updating a pointer.
- `frag_move_addq_cmp_bge_bra`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `copy_data_block`: Writes zero to a global variable, then if a second global variable is non-zero, it decrements it and enters a loop to copy words from one memory location to another using a pointer.
- `frag_movem_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 128 to a fixed memory address, then tests bit 7 of d0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `toggle_interrupt_state`: Sets specific bits in the interrupt request and interrupt enable registers, then updates a global byte based on its current value or decrements a global byte and returns if it reaches zero.
- `frag_move_rts`: Short code fragment that copies 32896 to a fixed memory address, then copies 128 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `configure_audio_hardware`: Loads audio parameters from a table using an index, updates a global byte, and if a specific bit in the interrupt request register is set, writes the channel, length, period, and volume from the table to the audio registers and enables DMA and interrupts.
- `load_and_parse_object_data`: Attempts to open a file and validates its header by checking for specific four-byte magic constants, including TOTL, COLR, and BMFO. If valid, it iterates through a table of objects, reading their properties and executing a routine for each entry based on a bitmask check against a byte at offset 16 of the object structure.
- `check_plane_identifier`: Pushes three arguments onto the stack and calls another routine, then compares a value at a global variable against the constant an address; if they match, it calls another routine, otherwise it pushes three more values from the stack and a global variable and calls another routine before returning.
- `fetch_buffered_byte`: Checks if a pointer in a structure equals 512; if so, it wraps the pointer or calls another routine to handle the buffer boundary, then increments a counter in a structure and returns a byte from a table using that counter.
- `transfer_buffered_bytes`: Fetches bytes from a buffer using a pointer in a structure, handles buffer wrapping or boundary conditions by calling another routine, and writes the bytes to a destination memory area using a loop.
- `loop_and_verify_load`: Calls a routine with a pointer to a global variable and loops if the return value in d0 is not zero, then calls another routine with a pointer to a global variable and returns 0.
- `validate_and_load_apk`: Calls a routine with two parameters, then calls another routine with three parameters including a global variable; if the value at a global variable matches the constant 'TOTL', it enters a loop that repeatedly calls a routine to parse data, checks if the global variable matches 'APKP' or 'ATAD', and updates a pointer and a counter in a structure.
- `verify_load_result`: Pushes three arguments onto the stack and calls another routine, then compares the result against negative one; if the result is negative one, it calls another routine and sets d0 to zero, otherwise it branches to another location.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `verify_adpk_header`: Performs two calls to another routine, then a third call to another routine, and checks if a global variable matches a specific 32-bit constant; if it matches, it branches to another routine, otherwise it calls another routine with a 16-bit value from offset -2 and returns 0.
- `verify_adat_header`: Calls another routine twice with various parameters, then checks if a global variable contains a specific 32-bit constant; if it matches, it calls another routine and branches to another routine, otherwise it calls another routine with a 16-bit value from offset -2 and returns 0.
- `allocate_and_verify_packet`: Calculates a value from a global variable, calls another routine with a pointer, and if the result is non-zero, stores it at offset -10 of a structure in a5 and loops; otherwise, it calls another routine with a 16-bit value from offset -2 and returns 0.
- `process_data_loop`: Increments a 16-bit value at offset -2 of a structure in a5 and a 32-bit value at offset 12 of the same structure, then calls another routine with a pointer from offset -10 and loops if a 16-bit value at offset -2 is less than a global constant.
- `execute_callback_and_clear`: Stores a value at an offset from a register, calls another routine with a pointer and a value, and then clears a byte at a location derived from a register.
- `frag_link_movea_addq_move_ext_and_unlk`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a0, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then sign-extends d0, then masks d0 with 255, then removes the stack frame held in a5, then returns.
- `execute_blt_area_fill`: Waits for the DMA controller to become idle, then calculates Blitter parameters including source/destination addresses, widths, heights, and modes based on two input structures.
- `execute_dual_traps`: Pushes nine 32-bit values from the stack onto the stack, calls a routine with a pointer to a global variable, then calls another routine with the same pointer to the global variable.
- `process_graphics_data_tables`: Initializes several global status bytes and counters, then iterates through multiple data tables to perform operations based on values stored at specific offsets within table entries.
- `execute_graphics_sequence`: Performs three consecutive area fill operations by loading parameters from tables based on global indices and calling another routine, then calls a final routine with a value from a global variable.
- `execute_graphics_sequence_2`: Increments a global variable, compares it against a value in a table, and then performs a sequence of calls to various routines to handle different data expansion and blitting tasks based on global indices.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_single_blitter_transfer`: Calculates a blitter size from a structure in a6, sets the blitter control registers, and calls another routine to perform one transfer.
- `setup_multiple_blitter_transfers`: Calculates a blitter size from a structure in a6, sets the blitter control registers, and calls another routine four times to perform transfers using different offsets from the structure.
- `setup_three_blitter_transfers`: Calculates a blitter size from a structure in a6, sets the blitter control registers, and calls another routine three times to perform transfers using different offsets from the structure.
- `setup_five_blitter_transfers`: Calculates a blitter size from a structure in a6, sets the blitter control registers, and calls another routine five times to perform transfers using different offsets from the structure.
- `setup_blitter_area_copy`: Sets blitter control registers with specific mask and mode values, then performs three transfers by copying data from a source structure to a destination structure provided in a2.
- `setup_blitter_area_copy_four`: Sets blitter control registers with specific mask and mode values, then performs four transfers by copying data from a source structure to a destination structure provided in a2.
- `setup_blitter_area_copy_five`: Sets blitter control registers with specific mask and mode values, then performs five transfers by copying data from a source structure to a destination structure provided in a2.
- `query_and_log_chip_parameters`: Calls another routine twice to retrieve two values by shifting the results right by 10 bits, then calls execute_dual_traps with a global variable and these two values to log a formatted string containing chip and fast kinetic data.
- `process_compressed_data_expansion`: Iterates through a nested structure of pointers and counts to expand data into a destination buffer, performing conditional blitter transfers and memory copies based on values retrieved from a table.
- `frag_movem_move_andi_beq_lea_addq_jsr_r`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `setup_blitter_transfers`: Loads a pointer from a table, calls another routine, then performs a second call using a pointer and an offset, and finally calls a third routine with two parameters.
- `parse_resource_table`: Parses a data structure by identifying specific four-byte markers and executing a sequence of subroutines to extract parameters.
- `expand_compressed_data`: Iterates through a list of source pointers and counts, performing byte-wise copies and expansions into a destination buffer based on values read from the source.
- `expand_compressed_data_conditional`: Performs a conditional expansion of data from a source buffer to a destination buffer, where the number of iterations and the expansion logic depend on a bitmask in a third parameter.
- `blit_sprite_layers`: Reads a count and multiple source pointers from a structure to perform word-wise bitwise OR operations or direct copies into a destination buffer.
- `perform_structured_memory_blit`: Reads a control structure to determine a transfer mode, then performs a block memory operation by either copying a range of words or performing bitwise OR operations between multiple source word arrays into a destination array.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_move_dbra_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_move_or_dbra_bra`: Short code fragment that copies the memory at a0 to a0, then copies the memory at a0 (advancing a0) to d2, then merges the memory at a2 (advancing a2) into d2, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `combine_and_store_words`: Loads three word values from a structure in a0 and two other pointers derived from a0, performs a bitwise OR on them, and stores the result into a destination pointed to by a1 within a loop controlled by d1.
- `frag_movea_bra_5`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_6`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_7`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_8`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_9`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_10`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_11`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `combine_and_store_words_2`: Loads four pointers from a structure, then enters a loop that performs a bitwise OR on four words and stores the result in a destination, repeating for the count in d1.
- `configure_blt_transfer`: Sets several Blitter registers using a pointer from the stack, including the source address, mask, and size, then waits for a DMA bit to clear before returning a calculated size value.
- `load_resource_package_assets`: Attempts to load a resource package and, upon success, sequentially loads multiple specific data assets including graphics and animation frames by calling various parsing and expansion routines.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_link_pea_jsr_addq_tst_bne_moveq_un`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `push_address_and_call`: Clears a byte at an offset from a global variable, pushes a value from a global variable and its associated address onto the stack, calls another routine, and then branches to another routine.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (subq.w, addq.b) and then falls through into the code that follows, with no return of its own.
- `frag_link_movem_move_add_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then loads 0 into d4, then jumps to another point in the code.
- `frag_movea_move_tst_ble_cmp_blt_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to d5, then tests d5, then branches if the comparison was less or equal, then compares d5 with 64, then branches if the comparison was less, then copies the memory at an offset from a5 to a0, then copies 127 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_asl_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d5 to d0, then shifts d0 left by 1, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_tst_bge_cmp_bgt_movea_move_bra`: Short code fragment that tests d5, then branches if the comparison was greater or equal, then compares d5 with 191, then branches if the comparison was greater, then copies the memory at an offset from a5 to a0, then copies 128 to the memory at a0, then jumps to another point in the code.
- `update_memory_loop`: Adds a byte from a register to another byte in a register, stores the result at an offset from a pointer in a5, increments that pointer and a counter, and loops if the counter is less than a value at an offset from a5.
- `dispatch_callback_parameters`: Calls process_callback_list and recursively_process_nested_data multiple times, passing a specific 16-bit value and a pointer from a table as arguments for each call.
- `load_required_game_resources`: Sequentially attempts to load a series of resource files by calling a parsing routine and a loading routine for each file, returning 1 only if every file in the sequence is successfully loaded, otherwise returning 0.
- `process_structured_blitter_list`: Iterates through three distinct loops of structures in a table to perform memory operations, calling a routine to process each entry and updating a value at offset 4 of the structure.
- `process_sprite_callback_list`: Iterates through a list of pointers, calling a routine with a pointer from the list and then calling another routine with a pointer and a 16-bit value.
- `execute_multiple_blt_transfers`: Performs up to four Blitter transfers by updating Blitter control and size registers with values derived from a pointer in a0 and waiting for the DMA controller to finish each step.
- `execute_blt_operation`: Waits for the DMA controller to be idle, then calculates source and destination coordinates, widths, heights, and bitplane offsets to configure the Blitter hardware for a block transfer.
- `allocate_and_initialize_launch_bitmaps`: Attempts to allocate memory for launch bitmaps and, if successful, initializes a structure with specific parameters, iterates through a list of four pointers to update their internal values, and performs several memory blits and data expansions using a table of parameters.
- `calculate_coordinate_differences`: Calculates the difference between two pairs of 16-bit values stored in a structure, updates two status words at offsets 24 and 28, and performs conditional updates to several other offsets in the structure based on the comparison of the calculated differences.
- `process_audio_callback_data`: Updates audio volume and processes a structured list of callback data by iterating through a table, performing memory copies, and calling various subroutines to handle nested data and conditional expansions.
- `process_callback_and_blit_data`: Calls a routine with several parameters to initialize a process, then iterates through a table of four entries to call a routine for each, updating a value in the table with the result.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then copies 130 to a fixed memory address, then copies 125 to a fixed memory address, then copies 200 to a fixed memory address, then copies 55 to a fixed memory address, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `frag_movem_move_andi_beq_addq_jsr_rte`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `process_indexed_table_data`: Uses a byte from a global variable as an index into a table to fetch a pointer and calls another routine, then uses the same index to fetch a second pointer and an additional value to call a third routine.
- `initialize_and_call_supervisor`: Fills a memory block with zeros using a loop, updates two global pointers with the address of the ExecBase and a stack pointer, and calls a supervisor routine if a specific bit is set in the hardware attention flags.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `execute_bytecode_command`: Calls parse_bytecode_stream and then clears a byte at a memory location pointed to by a value retrieved from a global pointer.
- `update_pointer_table`: Increments a global pointer and stores a byte from the stack into the memory location pointed to by that global pointer.
- `process_conditional_data_copy`: Checks a value at offset 20 of a structure and, if it equals 4, performs a series of comparisons and calls two different routines to copy data from a table to a destination, potentially writing a constant value if certain conditions are met.
- `parse_bytecode_stream`: Parses a sequence of bytes to interpret commands, updating various values in a structure based on specific byte markers.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `prepare_signed_division_operands`: Takes the absolute values of two 32-bit integers in d0 and d1, stores the sign of the divisor in d4 by adding 1 if d0 is negative, and calls perform_signed_division before branching to another routine.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `perform_64bit_division`: Performs a 64-bit division by checking if the divisor is a 16-bit value; it either uses 16-bit division instructions or executes a loop to perform long division via repeated subtraction and bit shifting.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_576`: Library stub: loads a library base from a global variable and calls the library function at offset minus 576 of that base, returning its result to the caller.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_position_from_table`: Extracts a value from a table using a masked and shifted byte from the stack, calls a routine to modify it, and then adds the result to a global value before storing it at an offset in a structure.
- `populate_data_arrays`: Performs a series of loops that repeatedly call two routines to fetch values and store them into four different memory tables at offsets 1f3e2, 1f4e2, 1f5e2, and 1f6e2.
- `update_audio_hardware`: Enables a DMA channel via the DMA controller, iterates through a sequence of data bytes to update audio period, volume, and length registers, and calls play_music_sequence when specific control bytes are encountered.
- `update_audio_register_set_1`: Loads a pointer from a global variable, writes a 32-bit value from a constant to offset 20 of the structure in a0, writes a 16-bit value to offset 24 of a0, stores a pointer to a table in offset 26 of a1, and writes a 16-bit value to offset 24 of a0 before branching.
- `update_audio_register_set_2`: Loads a pointer from a global variable, writes a 32-bit value from a constant to offset 20 of the structure in a0, writes a 16-bit value to offset 30 of a0, stores a pointer to a table in offset 26 of a1, and writes a 16-bit value to offset 24 of a0 before branching.
- `update_audio_register_set_3`: Loads a pointer from a global variable, writes a 32-bit value from a constant to offset 20 of the structure in a0, writes a 16-bit value to offset 30 of a0, stores a pointer to a table in offset 26 of a1, and writes a 16-bit value to offset 24 of a0 before branching.
- `update_audio_hardware_parameters`: Writes a longword from a memory location into an offset of a structure pointed to by a value at a negative offset of a6, sets a 16-bit value at offset 30 of that structure, stores a pointer to a table into offset 26 of a structure pointed to by a negative offset of a5, and writes a 16-bit value at offset 24 of a structure pointed to by a negative offset of a5 before branching to another routine.
- `play_music_sequence`: Iterates through a sequence of data bytes to update Amiga audio hardware registers including period, volume, and length, while using DMACON to enable DMA channels.
- `execute_linked_list_callbacks`: Increments a global counter and iterates through a linked list, calling a function pointer stored in each node if a specific value in the node is less than or equal to the global counter.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
