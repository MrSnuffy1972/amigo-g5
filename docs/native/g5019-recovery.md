# Game 5019 (Running Man, The (1989)(Grandslam)[0382]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05019). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9587541 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 27 raw-word lines |
| Functions named and described | pass, 242 of 242 named (0 author symbols), 242 of 242 described (90 by rule, 133 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3153 of 3153 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7153 of 7154 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3996208 |
| code | 25970 |
| data | 5556139 |
| padding | 8 |
| unused | 9216 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).adf:bootblock | 1 | 267 | 24 |
| Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf#adf:bootblock | 1 | 267 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6284 | 184 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 336 | 10 |

## Cases handled

- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted; T1.0-79.1: Unformatted*)
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted; T1.0-79.1: Unformatted*)
- Running Man, The (1989)(Grandslam)[0382]/Running Man, The (1989)(Grandslam)[0382](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 2934 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 219 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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

- `initialize_structure_and_loop`: Calculates a value based on a word from a structure, stores it in a table, and then enters a loop that clears eight 16-bit words at specific offsets within that table.
- `call_trap_with_calculated_value`: Calculates a value by adding a constant to a parameter, shifting and masking it, calls a multiplication routine, and then calls a trap routine with the result.
- `execute_trap_with_multiplied_argument`: Calculates a value from a parameter, calls a multiplication routine, and then calls another routine with both the calculated value and a second parameter from the stack.
- `clear_word_array`: Clears a series of 16-bit words in an array starting at a pointer provided in a2, looping until a counter derived from a second parameter is reached.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `process_linked_list_data`: Calls a routine to fetch a value, then enters a loop that adds a value from a structure to a memory location pointed to by another structure, and finally calls another routine.
- `process_linked_list_nodes`: Calls a routine with three arguments, then enters a loop that adds a value from a structure to a memory location pointed to by another structure member, incrementing a counter until it reaches a limit, and finally calls another routine.
- `iterate_and_call_table_entries`: Compares a local counter against a global 16-bit value in a loop; if the counter is less than the global value, it increments a global index, retrieves a pointer from a table using that index, and calls two other routines before incrementing the local counter.
- `clear_memory_on_trap`: Calls a trap and, if the result is not negative one, clears a series of 16-bit words in a memory block using a loop.
- `execute_trap_with_args`: Pushes a pointer to the stack, calls a trap, and returns with a value from the stack.
- `execute_trap_two`: Saves all registers to the stack, executes a software interrupt with d1 set to 2, and restores all registers before returning.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `load_address_and_trap`: Loads a pointer from a local variable into a0, loads a value from a local variable into d0, and calls a trap with d1 set to 5.
- `execute_trap_six`: Loads a value from the stack into d0, saves all registers, executes a software interrupt with d1 set to 6, and restores all registers before returning.
- `multiply_and_trap`: Loads a pointer into a0, performs an unsigned 16-bit by 32-bit multiplication using a local variable, and calls a trap with d1 set to 7.
- `execute_trap_only`: Calls a trap with d1 set to 9.
- `load_halfword_and_trap`: Loads a 16-bit value from a local variable into d0 and calls a trap with d1 set to 10.
- `execute_trap_only_2`: Calls a trap with d1 set to 11.
- `clear_spr_data`: Sets a bit in a hardware register and enters a loop that clears eight 16-bit words in two separate hardware data registers.
- `reset_interrupts_and_enable_dma`: Disables all interrupts by writing to the interrupt enable register, clears the interrupt request register by toggling the highest bit, and enables specific DMA channels before calling another routine.
- `frag_jsr_move_tst_bne_bra`: Short code fragment that calls another routine, then copies 384 to a fixed memory address, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_addq_tst_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `configure_audio_and_dma_subsystems`: Initializes audio and DMA settings by writing to the coprocessor and DMA controller registers, then executes a sequence of subroutines that manage linked lists, memory blocks, and data tables.
- `frag_link_move_clr_moveq_bra`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then clears a fixed memory address (2 times in a row), then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 10, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_2`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 5, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_3`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 6, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_blocks`: Loops up to six times to clear 32-bit words at an offset from a base address in d4, then clears two specific 32-bit words and performs a branch.
- `clear_memory_table`: Loops 18 times to clear 4-byte words at an offset from a base address determined by d4, then clears three specific 2-byte words and returns.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_4`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 11, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_loop`: Loops 10 times to clear 4-byte words at an offset from a base address determined by d4, then returns.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_5`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 14, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_extended`: Loops 20 times to clear 4-byte words at an offset from a base address determined by d4, then clears a 2-byte word at a fixed address and returns.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_6`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 31, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_7`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 8, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_8`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 3, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_short`: Loops 5 times to clear 4-byte words at an offset from a base address determined by d4, then clears two 2-byte words at fixed addresses and returns.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_9`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 26, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_memory_and_pop`: Loops 5 times to clear 4-byte words at an offset from a base address determined by d4, clears a 2-byte word at a fixed address, and returns with a value popped from the stack.
- `test_two_structure_initializations`: Calls another routine with four parameters, and if the result is non-zero, calls it again with the same parameters and stores the results in two different global variables.
- `verify_dual_parameter_results`: Calls another routine with four parameters and stores the result in a global variable; if that result is non-zero, it calls the same routine again with the same parameters, stores that second result in a different global variable, and returns one if both calls succeeded or zero otherwise.
- `initialize_and_process_data`: Checks a global pointer, calls another routine, and if successful, sets the DMA controller to enable a channel, updates a hardware register, and loops sixteen times to copy words from a source table to a destination table.
- `load_and_configure_data_block`: Calls another routine to retrieve a value, and if non-zero, performs a series of operations including updating a structure with audio and DMA settings, calling several other routines, and entering a loop that waits for a value at a specific memory location to change.
- `copy_four_words`: Copies four 32-bit words from a source table to a destination table, splitting each word into two 16-bit parts stored at 4-byte intervals.
- `unpack_five_longwords`: Reads five longwords from a table starting at an offset of 8 from a pointer stored in a global variable, then splits each longword into two 16-bit words and stores them into a destination table at 4-byte intervals.
- `copy_three_words_offset`: Copies three 32-bit words from a source table to a destination table starting at an offset of 74 from the destination pointer, splitting each word into two 16-bit parts.
- `call_multiple_subroutines`: Calls a routine seven times with different constant arguments and a pointer to a global variable, then returns 1.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `process_conditional_structure_elements`: Calls another routine, and if the result is non-zero, iterates through a structure, calling another routine for each bit set in a byte at offset 23, storing the result in a table, and potentially calling a routine to clear memory or update a byte at offset 4 of the structure.
- `iterate_and_call_table`: Iterates through a structure based on a byte value, calling a routine with calculated parameters if certain bitmask and pointer conditions are met, and finally calls another routine with a constant.
- `frag_link_pea_jsr_addq_move_bne_moveq_u`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_movea_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_pea_move_jsr_addq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `execute_conditional_trap_2`: Pushes two longwords onto the stack, calls a routine, and if the result in d0 is not zero, branches to an earlier instruction.
- `execute_conditional_trap`: Calculates a value based on a 16-bit integer from a structure, stores it in a structure member, calls a routine with a pointer, and if the result is non-zero, calls another routine before potentially calling a third routine and returning.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `dispatch_nested_pointers`: Tests a longword at an offset from a pointer; if non-zero, it pushes two values from that pointer onto the stack and calls a routine, then pushes a constant and the pointer itself to call another routine.
- `process_structure_data`: Calls a routine with two parameters, and if the result is not zero, it either calls another routine to update a pointer in a structure or copies several fields from one structure to another based on a byte value at offset 9.
- `iterate_and_clear_structure_pointers`: Iterates through a list of pointers stored at offset 8 of a5, calling another routine for each non-null pointer, and if certain conditions are met, calls another routine with parameters from the structure before clearing the pointer at the current location.
- `call_multiplied_argument_routine`: If a pointer in a structure is not zero, calls a routine using two extended longwords derived from the structure and then clears the pointer.
- `call_library_and_copy`: Calls a routine using a value from a structure as an argument, then uses the result to copy a 16-bit word from a memory location to another location.
- `copy_word_array`: Loops a number of times specified by a value in a global variable to copy 16-bit words from one array to another, where the array addresses are stored in other global variables.
- `frag_link_tst_bne_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_link_pea_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `traverse_and_process_table`: Loops through a table of pointers, and for each non-zero pointer, it loops through five sub-elements to call a routine if a 16-bit value is non-zero, then calls another routine and clears the original pointer.
- `allocate_audio_packet`: Calls another routine with two parameters, stores the result in a location at offset minus four of a5, and if the result is non-zero, calls another routine before returning.
- `update_structure_from_allocation`: Calls a routine to allocate memory, and if successful, stores the result in a pointer at offset -4 of a5 and copies two 16-bit words from a structure at offset 8 of a5 to the new structure.
- `copy_and_modify_structure_fields`: Copies a 16-bit word from an offset of 6 in one structure to an offset of 6 in another structure, modifies a 16-bit value in a structure by shifting it right by 1 and storing the result at offset 4, copies a 16-bit word from offset 8 of the first structure to offset 8 of the second structure, and branches to another routine.
- `iterate_and_clear_pointers`: Loops through a list of pointers, and if a pointer and its target are non-zero, it calls a routine with a calculated size and then calls another routine to clear the pointer.
- `frag_link_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_lea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_lea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49280 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 128 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `update_state_and_rotate_buffer`: Sets a bit in the interrupt request register and performs conditional data updates based on a status byte.
- `update_buffer_and_dma_state`: Updates interrupt request and DMA controller registers based on a status byte, then performs conditional data transfers including a large block copy from a table to a buffer, a series of word transfers from a pointer to a destination, and a circular buffer rotation using a loop.
- `frag_move_addq_cmp_bge_bra`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `shift_memory_block`: Clears a byte at a global location, then if a global word is non-zero, enters a loop that copies words from a source to a destination, shifting the block, and finally stores a value at the end of the destination.
- `frag_movem_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 128 to a fixed memory address, then tests bit 7 of d0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `toggle_interrupt_state`: Sets specific bits in the interrupt request and interrupt enable registers, then checks a global byte to either set it to 1, decrement it, or reset it to 0 and enable DMA and interrupts.
- `frag_move_rts`: Short code fragment that copies 32896 to a fixed memory address, then copies 128 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `configure_audio_hardware`: Fetches an audio structure from a table using a parameter, updates a global byte, and if an interrupt bit is set, writes the structure's channel, length, period, and volume to the audio registers and enables DMA and interrupts.
- `load_and_parse_object_data`: Attempts to load a file and validates its header by checking for specific four-byte magic constants representing TOTL, COLR, and BMFO. If valid, it iterates through a structure to read sub-objects, checking a bitmask to determine which elements to process and calling another routine for each valid entry.
- `validate_and_call_routine`: Calls a routine with three parameters, checks if the result matches a specific 32-bit constant, and if not, calls another routine before calling a third routine with three parameters derived from the stack and a global pointer.
- `fetch_buffered_byte`: Checks if a pointer in a structure equals 512; if so, it adjusts the pointer and calls another routine to fill a buffer, then increments a counter in a structure and returns a byte from a table using the counter as an index.
- `transfer_buffered_bytes`: Fetches bytes from a source via a routine call and writes them to a destination buffer, using a loop to handle multiple bytes or a specific count, and calls another routine to refill the buffer when necessary.
- `load_and_validate_apk`: Calls a routine with a pointer to a global variable and loops back to the start of the routine if the return value in d0 is non-zero; if the loop terminates, it calls another routine with a pointer to a global variable and returns zero, otherwise it calls another routine with a pointer to a global variable and returns one.
- `execute_file_operations`: Calls a routine with two arguments, then calls another routine with three arguments including a pointer to a global variable; if the second routine returns the constant value a fixed address, it calls a third routine and then returns with d0 set to zero.
- `check_allocation_status`: Calls a routine with three parameters, and if the result is not negative one, calls another routine; otherwise it calls a third routine and returns 0.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `validate_adpk_header`: Calls another routine multiple times with various parameters, and if a global variable does not match a specific constant, branches to another routine; otherwise it calls another routine and returns 0.
- `validate_adat_header`: Calls another routine twice with various parameters, and if a global variable does not match a specific constant, calls another routine with a sign-extended 16-bit value from a5 and returns 0; otherwise it branches to another routine.
- `allocate_audio_packet_2`: Increments a global variable, calls another routine with a pointer to that variable, and loops if the returned value in d0 is non-zero; otherwise it calls another routine with a sign-extended 16-bit value from a5 and returns 0.
- `process_apk_data`: Increments a 16-bit value at offset minus two of a5 and a 32-bit value at offset 12 of a5, then calls another routine and loops if a comparison between a sign-extended 16-bit value from a5 and a global variable fails.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (adda.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 196 into d2, then merges 138 into d2, then merges 238 into d2, then merges 130 into d2, then merges 76 into d2, then merges 106 into d2, then merges 236 into d2.
- `execute_callback_function`: Stores a parameter into a global memory location, calls a function pointer retrieved from a table, and then clears that memory location before returning.
- `frag_link_movea_addq_move_ext_and_unlk`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a0, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then sign-extends d0, then masks d0 with 255, then removes the stack frame held in a5, then returns.
- `perform_blitter_block_transfers`: Waits for the DMA controller to become available, then calculates source and destination coordinates, widths, and heights for multiple block transfers based on input structures.
- `execute_multiple_calls_with_parameters`: Pushes nine longwords from the stack onto the stack, calls another routine with a pointer to a global variable, and then calls another routine with the same pointer.
- `process_sprite_mask_tables`: Initializes several global status bytes and counters, then iterates through multiple tables of structures to perform calculations and conditional calls.
- `execute_blitter_sequence`: Performs three consecutive block transfers by fetching parameters from tables based on global indices and calling a blitter routine, then calls another routine with a value from a global variable.
- `execute_blitter_sequence_2`: Increments a global byte, then performs a series of blitter-related calls using values from tables and global pointers, and finally updates several global counters and indices in a loop.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_single_blitter_transfer`: Calculates a blitter size from a table, sets blitter control registers using a pointer in a0, and calls another routine.
- `setup_multiple_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine three times using different offsets from a0.
- `setup_three_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine three times using offsets 8, 12, and 16 from a0.
- `setup_five_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine five times using offsets 8, 12, 16, 20, and 24 from a0.
- `setup_blitter_area_copy`: Sets blitter control and area registers, then performs three blitter transfers using source and destination pointers from a0 and a2.
- `setup_four_blitter_area_copies`: Sets blitter control and area registers, then performs four blitter transfers using source and destination pointers from a0 and a2.
- `setup_five_blitter_area_copies`: Sets blitter control and area registers, then performs five blitter transfers using source and destination pointers from a0 and a2.
- `fetch_and_format_chip_and_fast_values`: Calls another routine twice to retrieve two values, scales them by shifting right by 10 bits, and then calls another routine with a global variable and these two scaled values to format a string containing chip and fast constants.
- `process_nested_data_blocks`: Iterates through a list of data blocks, performing conditional blitter transfers and memory copies based on values read from a table.
- `frag_movem_move_andi_beq_lea_addq_jsr_r`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `setup_blitter_transfers`: Calls a routine using a pointer from a table, then calls another routine with a pointer and an offset, and finally calls a third routine with two arguments.
- `parse_and_load_data_block`: Calls another routine to retrieve a data pointer, then iterates through a sequence of tagged blocks identified by four-character constants.
- `process_complex_data_blocks`: Iterates through a list of data blocks, performing conditional byte copies and multi-byte transfers based on values read from a source table.
- `process_conditional_data_transfers`: Iterates through a list of pointers, performing conditional byte copies and multi-byte transfers based on a bitmask in d1.
- `blend_sprite_layers`: Reads a control structure to determine a blending mode, then performs a loop to copy or bitwise OR multiple source word streams into a destination buffer.
- `perform_sprite_composition_blit`: Calculates a block size from a structure and uses a lookup table to select a bitwise composition mode.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_move_dbra_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_move_or_dbra_bra`: Short code fragment that copies the memory at a0 to a0, then copies the memory at a0 (advancing a0) to d2, then merges the memory at a2 (advancing a2) into d2, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `combine_word_data`: Performs a loop that reads a word from a source pointer, performs bitwise OR operations with words from two other pointers, and stores the result in a destination pointer.
- `frag_movea_bra_5`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_6`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_7`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_8`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_9`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_10`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_11`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `combine_word_data_2`: Enters a loop that performs bitwise OR operations on four words from different pointers and stores the result in a destination pointer, repeating for the count in d1.
- `configure_blt_transfer`: Sets up the Blitter by configuring its control registers, source address, and mask from a pointer in a6, calculates a width and height value, and waits for the DMA controller to finish the operation before returning the calculated size.
- `load_asset_sequence`: Attempts to load a series of data packets by calling a file loader and a structure processor for each asset, including border, character, and frame data.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_link_pea_jsr_addq_tst_bne_moveq_un`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `dispatch_callback_via_stack`: Clears a word at offset 8 of a global pointer, pushes a word from offset 4 of that pointer onto the stack, pushes the value at the pointer itself onto the stack, calls another routine, and then branches to another routine.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (subq.w, addq.b) and then falls through into the code that follows, with no return of its own.
- `frag_link_movem_move_add_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then loads 0 into d4, then jumps to another point in the code.
- `frag_movea_move_tst_ble_cmp_blt_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to d5, then tests d5, then branches if the comparison was less or equal, then compares d5 with 64, then branches if the comparison was less, then copies the memory at an offset from a5 to a0, then copies 127 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_asl_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d5 to d0, then shifts d0 left by 1, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_tst_bge_cmp_bgt_movea_move_bra`: Short code fragment that tests d5, then branches if the comparison was greater or equal, then compares d5 with 191, then branches if the comparison was greater, then copies the memory at an offset from a5 to a0, then copies 128 to the memory at a0, then jumps to another point in the code.
- `increment_and_store_byte`: Adds a byte from d5 to d0, stores the result at a memory location pointed to by a pointer in a5, increments that pointer and a counter in d4, and loops back to the start if the counter has not reached a value stored at an offset of a5.
- `dispatch_parameterized_subroutines`: Calls another routine multiple times, passing a global variable and a specific integer constant as arguments for each call.
- `load_asset_package_sequence`: Attempts to load a series of specific data files by calling a loading routine with various file pointers and parameters, returning 1 only if every file in the sequence is successfully loaded and parsed, otherwise returning 0.
- `process_object_list_and_blit`: Iterates through three distinct loops of object structures to update internal pointers and call a routine for each non-null entry.
- `process_sprite_blitter_list`: Iterates through a list of pointers, performing blitter transfers for each entry and updating a counter.
- `execute_multiple_blt_transfers`: Performs up to four Blitter transfers by updating the Blitter control and size registers with values derived from a pointer in a0 and various constants, waiting for the DMA controller to complete each transfer before proceeding to the next.
- `calculate_and_execute_blt_operation`: Waits for the DMA controller to become idle, then calculates source and destination coordinates, widths, heights, and bitplane offsets for a Blitter operation based on input structures.
- `allocate_and_initialize_launch_mask`: Attempts to allocate memory for a launch bitmap and mask, then initializes a structure with several parameters and calls a routine to perform a memory allocation.
- `calculate_signed_differences`: Calculates two signed differences from values in a structure, updates two pointers with sign-based 16-bit values, and then performs conditional data movement and arithmetic based on which difference is smaller.
- `manage_audio_and_sprite_data`: Updates the audio volume register and manages a table of structures by iterating through them to perform conditional data transfers, blitter-based sprite compositions, and memory copies.
- `process_object_table_and_blit`: Iterates through a table of four pointers, calling another routine for each to update a value at offset 4 of the structure and then calling another routine with the pointer.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then copies 130 to a fixed memory address, then copies 125 to a fixed memory address, then copies 200 to a fixed memory address, then copies 55 to a fixed memory address, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `frag_movem_move_andi_beq_addq_jsr_rte`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `process_indexed_transfers`: Uses a byte from a global variable to index into a table to push a pointer onto the stack and call a routine, then repeats a similar indexing process to push two pointers and call another routine, finally updating several global variables and a bitmask.
- `initialize_memory_and_call_supervisor`: Fills a memory block with zeros using a loop, updates two global pointers with the address of the ExecBase and a stack pointer, and calls a routine via the supervisor if a specific bit in the hardware status register is set.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `parse_bytecode_stream`: Stores a pointer in a global variable, calls a routine with a pointer and an offset, clears a byte at the location pointed to by a global variable, and restores registers before returning.
- `update_global_byte`: Increments a global pointer, stores a byte from the stack into the location pointed to by that global pointer, and returns the byte.
- `process_conditional_buffer_copy`: Checks a value in a structure and, if certain conditions regarding signed values are met, calls two different routines to copy data from a table into a buffer and potentially writes a constant byte to a buffer offset.
- `parse_bytecode_instruction_stream`: Parses a stream of bytes to interpret a custom instruction set, updating a local structure with values, lengths, and pointers based on specific byte markers.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `prepare_signed_division_operands`: Normalizes the signs of two 32-bit values by negating them if they are negative and updates a status register in d4 to track the sign of the first operand, then calls perform_signed_division and branches to another routine.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `perform_long_division`: Performs division on 32-bit values, using 16-bit division for smaller values or a loop-based subtraction method for larger values to calculate a quotient and remainder.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_576`: Library stub: loads a library base from a global variable and calls the library function at offset minus 576 of that base, returning its result to the caller.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_position_from_table`: Extracts a value from a table using a masked and shifted byte from the stack, calls a routine to modify it, and then adds the result to a global value stored at an offset in a structure.
- `fill_tables_with_processed_data`: Initializes a table with halved values from another table, then enters four successive loops that call two routines to fetch data and store it into different table locations.
- `update_audio_hardware_registers`: Iterates through a sequence of bytes from a table to update the Amiga audio period, volume, and length registers for a specific DMA channel, and calls play_music_sequence when encountering specific command bytes.
- `update_audio_parameter_one`: Copies a longword from a specific address to offset 20 of a structure in a5, writes 45 to offset 30 of that structure, stores a pointer to a table in offset 26 of a1, writes 1500 to offset 24 of the structure, and branches to another routine.
- `update_audio_parameter_two`: Copies a longword from a specific address to offset 20 of a structure in a5, writes 60 to offset 30 of that structure, stores a pointer to a table in offset 26 of a1, writes 1500 to offset 24 of the structure, and branches to another routine.
- `update_audio_parameter_three`: Copies a longword from a specific address to offset 20 of a structure in a5, writes 40 to offset 30 of that structure, stores a pointer to a table in offset 26 of a1, writes 1500 to offset 24 of the structure, and branches to another routine.
- `update_audio_parameter_four`: Copies a longword from a specific address to offset 20 of a structure in a5, writes 10 to offset 30 of that structure, stores a pointer to a table in offset 26 of a1, writes 2436 to offset 24 of the structure, and branches to another routine.
- `play_music_sequence`: Iterates through a sequence of bytes from a table, updating Amiga audio hardware registers including period, volume, and length, and uses DMACON to enable DMA channels.
- `iterate_and_call_linked_list`: Increments a global counter and iterates through a linked list of structures, calling a function pointer stored within each structure if a comparison with the counter succeeds.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
