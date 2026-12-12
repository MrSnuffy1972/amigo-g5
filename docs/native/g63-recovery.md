# Game 63 (SWIV v1.5 0038): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00063). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (928382 top-level bytes in 35 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 27 of 27 units identical (bytes and relocations), 39 raw-word lines |
| Functions named and described | pass, 786 of 786 named (0 author symbols), 786 of 786 described (135 by rule, 651 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4341 of 4343 (99.95%) |
| Recovered without load address (counted in proof 1, flagged) | 7168 bytes, 76 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10254 of 10256 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 26805 |
| code | 36406 |
| data | 863543 |
| padding | 604 |
| unused | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| SWIV.Slave | 1 | 316 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8185 | 595 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 131 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 68 | 36 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| Disk.1 bytes 0-5120 (code never loaded by a reference run) | 1 | 1079 | 58 |
| Disk.1 bytes 6144-7936 (code never loaded by a reference run) | 1 | 134 | 10 |
| Disk.1 bytes 10240-10496 (code never loaded by a reference run) | 1 | 62 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 112 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 112 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |

## Cases handled

- SWIV_v1.5_0038/SWIV/Disk.1: raw disk image (847424 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- runtime segment an address: 4110 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 35 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 3 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- SWIV_v1.5_0038/SWIV/Disk.1: bytes 0-5120 look like code no run loaded: recovered position-independently (load address unknown)
- SWIV_v1.5_0038/SWIV/Disk.1: bytes 6144-7936 look like code no run loaded: recovered position-independently (load address unknown)
- SWIV_v1.5_0038/SWIV/Disk.1: bytes 10240-10496 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 displacement, 1 immediate
- SWIV_v1.5_0038/SWIV/Disk.1: 3 logged loads cover 7168 bytes of the image
- SWIV_v1.5_0038/SWIV/Disk.1: 12 track-loaded chunks found in recovered runtime segments and classified through them
- RAMSCAN: 19 confirmed routine segment(s) from the run-end RAM image, 1076 bytes, added as run-time units
- 1 packed track region(s), 836160 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `copy_and_execute` (runtime segment an address): Copies data between memory locations using byte-by-byte operations, executes multiple indirect call lists, and performs conditional copying based on pointer comparisons. Kind: copy protection. Pass path: The routine executes a series of indirect calls and sequences that likely validate the presence of specific data or code patterns in memory, suggesting a check for legitimate copy (e.g., disk/track integrity). If the check passes, execution.
- `handle_input_and_update` (Disk.1 bytes 0-5120 (code never loaded by a reference run)): Processes input data from hardware registers, updates internal state variables, and configures interrupt settings. Kind: disk track check. Pass path: The routine decrements a counter at -an address(a6) and continues execution if the counter is non-zero, suggesting a loop-based track validation check..
- `configure_disk_dma` (Disk.1 bytes 0-5120 (code never loaded by a reference run)): Sets up DMA parameters for disk operations, waits for completion with timeout, and manages retry logic based on status flags. Kind: disk track sync check. Pass path: the routine returns 1 if the check passes (i.e., when sVar2 != -1 and the interrupt flag is set, leading to a call to u5__sub_049A() and then return 1)..
- `update_input_state` (Disk.1 bytes 0-5120 (code never loaded by a reference run)): Updates input state variables based on arithmetic operations, modifies hardware port bits depending on conditions, and calls other routines to process input. Kind: disk hardware check. Pass path: The check passes if the value in d0 (from sub_04D2) is non-zero, which leads to setting or clearing bits in CIAB_PRB and calling u5__sub_0516(). If d0 is zero, it skips the bit manipulation but still sets bit 2 of CIAB_PRB..
- `set_fire_button` (Disk.1 bytes 0-5120 (code never loaded by a reference run)): Sets bit 0 of a global variable, then configures hardware registers to enable fire button detection, and finally clears a bit in the hardware register before returning. Kind: disk track check. Pass path: the routine sets fire button (CIAB_PRB bit 7) and waits for CIAA_PRA bit 5 to clear, indicating a successful hardware interaction or specific disk state; if the check passes, it continues execution past the loop.
- `frag_bclr_moveq_bsr_bset_bra` (Disk.1 bytes 0-5120 (code never loaded by a reference run)): Short code fragment that clears bit 1 of a fixed memory address, then loads 1 into d0, then calls another routine, then sets bit 1 of a fixed memory address, then loads 1 into d0, then jumps to another point in the code. Kind: disk track check. Pass path: beq.b an address branch is taken (check passes).

## Functions


### SWIV.Slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `validate_checksum_and_branch`: Stores a pointer from a0 into a global variable and, if a value in a register is non-zero, sets the stack pointer and calls two routines via a pointer in a2.
- `set_hardware_values`: Stores the value negative one in a global variable and writes the word value 33696 to an offset of 150 in a structure pointed to by a4, then returns.
- `restore_interrupt_state`: Writes the value 18456 to the DMA control register and the value 6352 to the bitplane pointer register, then returns from an interrupt using the rte instruction.
- `restore_status_register`: Loads a pointer from an offset of 14 in a5 into a7, restores the status register from the stack, and returns.
- `decrement_counter`: Decrements a 16-bit word at an offset of negative 74 in a structure pointed to by a6, restores the status register from the stack, and returns.
- `store_pointer_to_structure`: Stores the value in a2 into a structure at an offset of 8 in a1, restores the status register from the stack, and returns.
- `patch_code_and_reconfigure_hardware`: Searches a memory range for specific instruction patterns to patch them with new values, then performs a memory scan to replace specific 32-bit constants within a large block.
- `update_structure_and_branch`: Increments the stack pointer by 2, stores the value from a3 into a structure at offset 84 of a4, stores the word in d0 into offset 58 of a4, and branches to another routine.
- `update_structure_and_branch_alt`: Increments the stack pointer by 2, stores the value from a0 into a structure at offset 54 of a4, stores the word in d0 into offset 58 of a4, and branches to another routine.
- `wait_for_interrupt_flag`: Stores the values in d1 and d0 into a structure at offsets 84 and 88 in a4, then loops until bit 6 of the interrupt mask register is cleared.
- `loop_video_port_value`: Pushes d1 onto the stack, compares the value in the video port register with itself, and if they are not equal, enters a loop that decrements d1.
- `update_video_display`: Reads a byte from the keyboard serial register, performs bit operations on it, and calls a video port loop routine multiple times based on conditions.
- `update_data_tables`: Checks a value in a structure at an offset of 4754 in a6 to select a table, then loops through the table to compare values and copy blocks of data to a destination if a condition is met, finally calling another routine.
- `toggle_bit_in_structure`: Stores the value 255 in a memory location and performs an exclusive OR on a 16-bit word at an offset of 12524 in a structure with the value 4.
- `write_constant_to_memory`: Writes the constant value an address to a global variable and returns.
- `calculate_and_check_interrupt`: Saves registers, calls another routine, calculates a value based on a global variable and a constant, checks the interrupt mask register, and if the mask equals 248, writes 34816 to a hardware register before returning.
- `compare_rotated_byte`: Rotates the byte in d0 right by 1, masks it to 8 bits, and compares it against two different constant values, branching to another routine if a match is found.
- `copy_memory_block`: If a value from a global variable is non-zero, it copies bytes from a source table to a destination pointed to by a0 using a loop; otherwise, it calls another routine via a pointer found in a table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `branch_to_subroutine`: Performs a short branch to a location within another routine.
- `set_ciaa_bit_and_loop`: Sets bit 0 of a byte at address a fixed address, calls a routine at an offset from a6, and then enters a loop that calls another routine twice before branching back to itself.
- `manage_memory_and_library_calls`: Compares d0 to a word at offset 10798 of a structure in a6, and if equal, copies d0 to offset 10802, calls a subroutine, calls a library routine, stores the result at offset 10790, calls another library routine, increments d0 by 8, calls a third library routine, and if a0 is not zero, calls another subroutine and branches to another location.
- `initialize_and_loop_data`: Calls a subroutine, calls a library routine, performs bitwise operations on values from a6 to prepare a pointer, calls another library routine in a loop using a counter from the stack, and calls several more subroutines and library routines.
- `load_address_from_offset`: Loads a specific address into a0 based on a value at an offset of a6, then decrements that value and returns.
- `decrement_global_counter`: Writes a value to an offset of a6, calls another routine in a loop while decrementing that value by eight until it reaches zero.
- `branch_to_offset_2`: Performs a signed byte subtraction on a value at offset 4674 of a6 and then branches to another routine.
- `initialize_audio_and_tables`: Initializes several values in a structure, clears a memory block using a loop, populates a table by iterating through a source, and sets several hardware registers including audio volume and DMA control.
- `call_routine_if_byte_set`: Tests a byte at offset 10544 of a structure in a6 and calls another routine if the byte is not zero.
- `update_audio_registers`: Increments a byte in a structure in a6, compares it to another byte in a6, and if it is less than the threshold, calls a subroutine; otherwise, it clears the byte and calls four subroutines to write values to audio hardware registers.
- `update_audio_channel_registers`: Calculates a value by reading a byte from a table using an index stored in a structure, shifts and adds it to a word from that structure, clears a word at offset 10814 of the structure, and calls another routine four times to write this value to the four audio channel registers.
- `update_object_properties_and_audio`: Fetches data from a table based on a calculated index to update a structure's position, size, and properties, then modifies audio registers and DMA settings.
- `update_index_from_table`: Increments a byte at an offset of a6 and masks it, then enters a loop that compares this value against a table to update the byte with a value from that table or clears it.
- `compare_and_set_flag`: Masks a 16-bit value from a4, stores it at an offset of a4, and then compares it to another value at an offset of a4 to either clear a byte or set it to one.
- `update_object_properties_and_audio_2`: Processes various object property updates by reading a control byte and performing arithmetic on values at specific offsets in a structure, including incrementing or decrementing counters, adjusting positions using a table of values, and updating hardware registers.
- `call_subroutine_at_offset_5eea`: Calls a subroutine located at a fixed offset within the executable.
- `call_subroutine_twice`: Calls another routine, moves the contents of d1 to d0, and then calls another routine again.
- `call_subroutine_at_5eea`: Calls a subroutine located at a fixed address.
- `execute_state_reset_loop`: Calls several subroutines, sets words at offsets 12524, 170, and 11170 of a structure in a6, clears a word at offset -2 of a structure in a6, stores a byte at offset 12324 of a structure in a6, calls a long sequence of subroutines, and then enters an infinite loop after setting a byte at offset 158 of a structure in a6.
- `handle_game_state`: Clears bit 1 of a byte at offset 12353 of a structure in a6, calls several routines, and if bit 3 of offset 12353 is set, it performs a series of memory operations and calls a routine with a pointer from a table, eventually either calling a routine with a word of 100 or returning.
- `increment_structure_word`: Calls two subroutines and adds 16 to a word at offset 3596 of a structure in a6.
- `update_status_byte`: Sets a byte at offset 3618 of the structure in a6 to zero, calls another routine, and if the zero flag is not set, calls another routine and then sets the byte at offset 3618 to 255.
- `modify_status_register_and_byte`: Saves the status register to the stack, sets a bit in a value at an offset of a6, subtracts a byte from another offset of a6 using a byte from a different offset, and restores the status register.
- `execute_complex_sequence`: Performs a large sequence of operations including testing a bit at offset 12353 of a6, calling multiple subroutines with various pointers, updating several words and bytes in a structure in a6, and calling library functions via offsets in a6.
- `call_invert_memory_range_wrapper`: Calls the routine that inverts eight longwords starting at the address stored in a6 and then continues execution into the next routine.
- `invert_memory_range`: Inverts eight longwords starting at an offset of a6 using a loop, then calls another routine.
- `call_routines_with_constants`: Calls a routine multiple times, passing different constant values in d0 ranging from 40 to 188.
- `load_address_and_branch_3`: Loads a constant address into a0 and branches to another routine.
- `iterate_and_call_data_structure`: Decrements a global variable in a loop and, while the value is non-zero, reads a three-byte sequence from a table to calculate arguments for a call to parse_and_call_structure.
- `traverse_and_call_data_structure`: Iterates through a data structure starting from a pointer, calculating a value from a byte and a register, and calls another routine with a constructed parameter.
- `update_counter_loop`: Calls another routine, adds a value derived from the result to a 16-bit word at offset 3530 of a6, and enters a loop that calls another routine while decrementing a value on the stack.
- `initialize_parameters_and_call_library`: Sets the sign flag based on a byte at offset 337 of a structure in a6, increments a word at offset 514 of a structure in a6, performs two subroutine calls with various register values, and finally calls a library routine with a pointer to a local address in a0.
- `update_and_loop_structure_values`: Clears a 16-bit word at offset 276 in a5, sets it to 832, moves that value to d0 and the value at offset 278 in a5 to d1, calls another routine, stores d0 at offset 11120 in a6, calls another routine, increments the value at offset 276 in a5 by 9, and loops if that value is less than 220; otherwise it performs a jump.
- `set_flag_and_write_registers`: Toggles a bit in memory, sets specific values in registers, and writes predefined constants to memory locations.
- `update_structure_values_3`: Disables interrupts, calls a library routine, and if the result is non-zero, calculates a value based on a shift of d5 and stores several words from d0-d6 into a structure at offset 276.
- `update_structure_values_2`: Moves words from offset 276 of a structure in a5 to d0-d2, calls two routines, moves words from offset 282 of a structure in a5 to d0-d1, adds d0 to offset 278 of a structure in a5, adds d1 to offset 280 of a structure in a5, and branches based on a byte at offset 149 of a structure in a6.
- `perform_arithmetic_loop_2`: Initializes registers from d0, d1, and d2, and enters a loop that performs arithmetic on d0, d1, d4, d5, and d6, including conditional branches and calls to another routine.
- `perform_arithmetic_loop`: Performs a series of arithmetic operations on d0, d1, d4, d5, and d6, including a loop that modifies d4 and d6 based on conditional branches.
- `calculate_offset_and_branch`: Calls another routine, increments d4 and decrements d5, then enters a loop that calculates a value in d6 based on d4 and d5 before branching to another routine.
- `perform_bitwise_or`: Checks a bit in a value at offset 290 of a5, and if it is not set, calls another routine twice using calculated pointers and values derived from a5 and d5.
- `initialize_sequence_and_increment`: Calls several subroutines, and if the zero flag is not set, clears a word at offset 11170 of a structure in a6, performs a sequence of calls with PC-relative addresses in a0, a1, and a2, and finally increments a word at offset 12532 of a structure in a6.
- `load_and_initialize_special_weapon_assets`: Checks a condition via a subroutine call, then loads a string, two image pointers, and a numeric value into a structure in a6 before calling a routine to process them.
- `branch_to_address`: Loads a constant into a0 and branches to another routine.
- `call_subroutine_with_parameters`: Stores four values from a1, a2, d1, and d2 into offsets 12340, 12344, 12348, and 12350 of a structure in a6, then performs three calls to another routine using different values in d1 and different base addresses in a0.
- `copy_and_process_data`: Stores a pointer from a0 into offset 12336 of a structure in a6, calls several routines, pushes 256 onto the stack, and enters a loop that calls a routine and decrements the stack pointer by 16 until the stack pointer is no longer greater than or equal to the original value.
- `update_bitmask_from_table`: Performs a bitwise AND operation on four 32-bit values retrieved from a table and stores the result into a destination pointer, repeating this process 5635 times in a loop.
- `copy_conditional_data`: Loads a pointer from offset 12336 in a6 and a destination address from offset 11134 in a6, then enters a loop that reads a 16-bit word from the source, conditionally calls another routine if a bitwise check on d7 passes, writes the word to the destination, and decrements a counter in d6.
- `loop_and_copy_data`: Stores three words from d0, d1, and d2 into a structure in a6, sets a word at offset 12326 of a6 to 1, and enters a loop that calls a routine and increments the word at offset 12326 until it reaches 8, then calls another routine if a word at offset 12334 is not zero.
- `copy_data_on_call`: Disables interrupts, calls a routine using an offset from a6, and if the zero flag is not set, copies three 16-bit words from offsets 12326, 12328, and 12332 in a6 to offsets 284, 288, and 292 in a0 before restoring interrupts and returning.
- `process_data_loop`: Increments a 16-bit word at offset 12334 of a6, then enters a loop that updates a pointer based on a value from a5, writes values to a destination, and calls another routine until a condition is met.
- `decrement_and_branch`: Decrements a 16-bit word at offset 12318 of a6 and then branches to another routine.
- `update_structure_from_library`: Disables interrupts, calls a library routine with 100 in d0 and a PC-relative address in a0, then if the zero flag is not set, stores d0, d1, and a1 into offsets 280, 282, and 292 of a structure in a0 before returning.
- `update_buffer_offset_and_process_string`: Copies a 16-bit word from offset 280 to offset 276 of a structure in a5, and if the value at offset 276 is less than 161, it calculates a new value by adding 130 to the original word and stores it at offset 284.
- `branch_to_another_routine`: Performs a short relative branch to another routine.
- `skip_non_space_characters`: Increments a counter and advances a pointer through a buffer as long as the bytes encountered are greater than 32.
- `loop_byte_processing`: Checks a longword at offset 18 of a structure in a5; if non-zero, it enters a loop that loads a byte from a pointer in a0, saves a0 and d0 to the stack, calls another routine, restores them, and repeats.
- `process_byte_and_compare`: Loads a byte from a pointer in a0 and increments a0, then if non-zero saves a0 and d0 to the stack, calls another routine, restores a0 and d0, and compares the byte in d0 against 32 and 10.
- `tiny_subq_rts`: Small routine of 2 instructions that subtracts 1 from a0, then returns.
- `dispatch_indirect_call`: Loads a longword from offset 288 of a structure in a5 into d1, and if d1 is non-zero, extends d0 to a longword and jumps to the address contained in d1.
- `filter_and_branch`: Masks d0 with a bitmask, compares d0 to 3, and if not equal, loads an address into a0 and branches to another routine.
- `shift_and_copy_word`: Multiplies a word in d0 by four, adds the result to a word at offset 280 of a structure in a5, copies that word to offset 276 of the same structure, loads a relative address into a0, and branches.
- `calculate_offset_and_copy`: Multiplies d0 by 6, adds the result to a word at offset 282 of a structure in a5, copies that word to offset 278 of the same structure, and branches to another routine.
- `compare_byte_and_branch`: Compares a byte in d0 to 4 and branches if not equal, otherwise loads a relative address into a0 and branches to another routine.
- `store_d0_and_branch`: Stores the word in d0 into offset 286 of a structure in a5 and branches to another routine.
- `compare_and_load_address_2`: Compares a byte in d0 to 1, branches if not equal, otherwise loads a relative address into a0 and branches.
- `call_and_branch`: Calls a subroutine and then branches to another routine.
- `compare_and_load_address`: Compares a byte in d0 to 2, branches to another routine if they are not equal, otherwise loads a long address into a0 and branches to another routine.
- `call_subroutine_and_store_pointer`: Calls a subroutine, clears the pointer in a0, stores the resulting pointer at offset 288 of the structure in a5, and branches to another routine.
- `check_and_call_routines`: Compares d0 to 32 and branches if not equal, otherwise calls two subroutines, then calls a third subroutine and branches to another routine.
- `increment_if_less`: Calls a routine, compares a word at offset 276 of a structure in a5 with a word at offset 284 of a structure in a5, and if the first is less than the second, calls another routine and increments the word at offset 276 of a structure in a5 by 4.
- `call_if_not_zero`: Checks if a 16-bit word at offset 286 of a5 is non-zero, and if so, calls another routine before returning.
- `loop_and_apply_offsets`: Loads words from offsets 276 and 278 of a structure in a5, then enters a loop that calls a subroutine twice per iteration while incrementing d1 by 4 and decrementing a stack value until it reaches zero.
- `loop_and_format`: Pushes d0 onto the stack, loads words from offsets 276 and 278 of a structure in a5, calls a routine with d0 set to 94, calls another routine with d0 set to 93 in a loop that decrements the stack pointer, and finally calls a routine if a word at offset 286 of a structure in a5 is non-zero.
- `copy_and_increment_offset`: Copies a 16-bit word from an offset of 280 to an offset of 276 within a structure in a5, then adds 6 to the value at offset 278.
- `calculate_clamped_value`: Calculates a value by summing several shifted 16-bit words from a structure, adjusting for a multiplier in a global variable, and stores the result at offset 182, clamping the final value to a maximum of 10.
- `reset_and_reinitialize_game_state`: Clears several fields in a structure, including counters and pointers, and performs a series of library calls to reset system state.
- `clear_structure_fields`: Clears three specific fields in a structure at offsets 3142, 3146, and 3190, clears a 16-bit field at offset 8 in three different sub-structures, and sets a byte at offset 166 to zero.
- `loop_on_condition`: Tests a byte at offset 165 of the structure in a6; if it is zero, it branches to another instruction, otherwise it calls another routine and loops back to the start of this routine.
- `loop_on_bit_set`: Sets bit 0 of a byte at offset 190 of a structure, then enters a loop that calls another routine if a condition is met.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_global_byte`: Clears a byte value at a fixed offset from the frame pointer and returns immediately.
- `store_pointer_and_call`: Stores a pointer into offset 30f0 of a6, calls another routine, and then calls a routine using a pointer at offset -59e of a6 in a loop.
- `process_event_commands`: Checks a byte at offset 240 of a6 and, if zero, compares a 16-bit word at offset -4 of a6 against several constants to perform specific writes to a global variable, a byte at offset 3041, a byte at offset 1029, or a byte at offset 160 of a6.
- `clear_word_at_offset`: Clears a 16-bit word at offset -4 relative to a6.
- `modify_structure_bits`: Branches to another routine; otherwise, it performs several operations including setting bit 4 of a byte at offset 12321 of the structure in a6, incrementing or decrementing a word at offset 12536, and clearing bit 0 of a byte at offset 165.
- `toggle_color_bit`: Toggles the most significant bit of a 16-bit word at offset 3528 in a structure.
- `toggle_bit_in_memory`: XORs a specific word value with data at a fixed memory offset and returns.
- `write_constants_to_offsets`: Writes predefined word values to multiple memory locations and returns.
- `invert_global_byte`: Inverts the value of a byte at a fixed offset from the frame pointer and returns.
- `modify_flag_on_bit_test`: Tests bit 2 of a byte at offset 12353; if set, it calls another routine and performs a bitwise OR on a 16-bit word at the address in a4 with the constant 24832.
- `conditional_update_loop`: Loads a word from a fixed offset in a6, branches if negative, calls another routine, stores a byte back to the same offset, then compares the frame pointer with the stack pointer and returns.
- `tiny_cmp_rts`: Small routine of 2 instructions that compares d0 with d0, then returns.
- `update_offset_value`: Masks a byte from a location at offset -1 of the structure in a6, compares it to 95, and if it matches, sets a 16-bit value at offset 3024 of the structure in a6 to 10; otherwise, it calculates a new value based on the byte and stores it at offset 3024 if it falls within a specific range, then clears a 16-bit word at offset -2.
- `compare_and_update_pointer`: Compares values in memory, updates pointers based on comparisons, and recursively calls itself with a modified parameter.
- `modify_structure_and_call_subroutines`: Performs bitwise OR operations on a value at offset 56 of a structure and a global variable, writes a byte to a memory location, calls two subroutines, and then stores a 32-bit value and a 16-bit value into offsets 276, 278, and 280 of a structure.
- `execute_conditional_sequence`: Calls a routine and, if the zero flag is not set, executes a sequence of calls using pointers loaded from a table, and finally calls another routine with the value 12 in d0.
- `execute_sequence_of_calls_3`: Calls several routines, including two that are conditionally executed based on the zero flag, loads two constant addresses into a0, and sets a 16-bit word at offset 10798 in a6 to 1 before calling another routine.
- `execute_conditional_routines`: Calls several routines, including one that takes a pointer from a PC-relative address, and branches based on the status of a previous routine call; it also calls a routine with d0 set to 8.
- `clear_flag_and_copy_data`: Clears bit 4 of a byte at offset 12353 of a structure in a6, calls several routines, and then copies four longwords from a table to offset 12504 of a structure in a6, applying a bitwise NOT to each longword after copying, before calling more routines.
- `process_callback_status_and_iterate`: Sets a 16-bit value to 4 at offset 12536 of the structure in a6, calls another routine with a pointer to a data constant, and checks bits 0 and 1 of a byte at offset 165 of the structure.
- `execute_callback_list_with_messages`: Checks specific bitmasks in a structure to determine which error or status strings to pass to a subroutine, then iterates through a list of function pointers and calls each one until a null pointer is encountered.
- `execute_callback_list`: Iterates through a list of pointers, calling another routine for each, and performs several conditional calls to other routines using values from a6 and d7.
- `save_registers_to_memory`: Disables interrupts by modifying the status register, calls a routine, and then stores the values of d0, d1, and d2 into offsets 276, 278, and 280 of a structure pointed to by a0.
- `update_structure_fields`: Copies two 16-bit words from a structure in a5 to offsets 320 and 324 of the same structure, calls four different routines, sets bit 6 of a byte at offset 397 of the structure, and branches to another location.
- `combine_bytes`: Performs a bitwise OR between a byte at offset 11231 of the structure in a6 and a byte at offset 11475 of the structure in a6, storing the result in d7 and returns.
- `set_d0_and_branch_2`: Sets register d0 to 1 and branches to another routine.
- `tiny_moveq`: Small routine of 1 instruction that loads 5 into d0.
- `update_counter_and_check_flags`: Calculates a value using a multiplication and an addition, stores it in a 16-bit word at offset 12322 of a6, and then conditionally calls other routines based on a byte at offset 160 of a6 and bit 2 of a byte at offset 12353 of a6.
- `update_control_flags`: Tests bit 4 of a byte at offset 12353 of the structure in a6; if it is set, it branches to another instruction, otherwise it calls another routine, sets bit 2 of the byte at offset 12353, or calls another routine and sets bit 0 of the byte at offset 12353.
- `increment_and_call_routines`: Calls another routine, increments a 16-bit word at offset ca of a6, calls another routine, and then branches to another routine.
- `set_d0_and_branch`: Sets d0 to negative one and branches to another routine.
- `execute_repeatedly`: Sets a word at offset 142 of the structure in a6 to one, calls another routine, and loops if the word at offset 142 is not zero.
- `loop_and_increment_offset`: Enters a loop that calls three routines, checks if a byte at offset 10544 of a structure in a6 is zero, increments a longword at offset -68 of the structure if it is, calls another routine, and repeats.
- `set_status_bit`: Compares a 16-bit word at offset -1040 of the structure in a6 to 2; if the value is less than 2, it clears bit 1 of a byte at offset 165 of the structure in a6, otherwise it sets bit 1 of that same byte.
- `process_counters_and_flags`: Enters a loop that modifies a word at offset 11170 based on a word at offset 228, updates a word at offset 11166 using a word at offset 11168, and calls two other routines if certain bits in a byte at offset 12353 are set.
- `swap_and_store_data`: Swaps two longwords at an offset in a structure, stores a word from a structure into a location pointed to by the first longword, and stores that same word into another location in a structure, then calls two other routines in a loop.
- `execute_four_subroutines_loop`: Calls four subroutines in sequence and then branches back to the start of the routine to repeat the process.
- `execute_library_calls_2`: Calls three different routines via offsets in a6, including a call to another routine, and loops if the return values are zero.
- `set_word_to_ffff`: Stores the word 65535 at offset 11552 of the structure in a6 and returns.
- `loop_on_return_value`: Calls a routine via an offset in a6, compares the result in d1 to 16384 and d0 to 32768, and enters a loop that calls two other routines based on these comparisons.
- `update_color_palette`: Calculates a palette index from a word at offset -66 of the structure in a6, then writes a series of 16-bit color values to the hardware registers starting at a fixed address, and finally updates a value at a fixed address based on a bit test of a word at offset -66.
- `process_data_with_stack`: Loads a pointer into a0, calls another routine, pushes a word onto the stack, loads a second pointer into a0, calls another routine, pops the word into d0, adds 16 to d0, and branches if d0 is less than 192.
- `call_with_constant`: Sets register d0 to 208 and calls another routine.
- `execute_parameterized_calls`: Calls several routines with specific 16-bit values in d0, then enters a loop that iterates through a data table using a global variable as a counter, calculating arguments for a routine call and setting bit 1 of a byte at offset 9 of a structure if a condition is met.
- `load_pointer_and_branch_3`: Loads a pointer into a0 and branches to another routine.
- `traverse_and_call_data_structure_2`: Iterates through a data table using a global variable as a counter, performing bitwise transformations on bytes to calculate arguments for a call to parse_and_call_structure.
- `iterate_and_call_data_structure_2`: Loads a pointer from a relative offset into a register and enters a loop that iterates through a data table, calling another routine with a calculated value and a pointer derived from the table entries, then sets bit 1 of a byte at offset 9 of a structure if the current entry is not a null terminator.
- `loop_with_increment`: Sets d0 to 22, pushes it to the stack, loads a pointer into a0, calls another routine, pops d0 from the stack, adds 48 to d0, and returns if d0 is 192 or greater, otherwise it branches back to the start of the routine.
- `parse_and_call_structure`: Extracts bytes from a pointer in a6, performs bitwise operations to calculate a value, and enters a loop that calls another routine and conditionally sets bit 1 of a byte at offset 9 of a6.
- `branch_to_obfuscated_long_update`: Performs a short branch to the routine that multiplies a 32-bit long at offset 11412 of the structure in a6 by two, optionally performs an XOR with a constant, and stores the result back with its high and low words swapped.
- `set_status_bit_and_recurse`: Sets bit 0 of a byte at offset 3795 of a structure in a6, then if bit 0 was not already set, clears a 16-bit value at offset 12314 of a6, calls another routine, increments that same 16-bit value by 8, calls another routine, and returns.
- `process_string_data`: Calls several routines, updates a value at offset 12316 of a structure in a6, and then enters a loop that reads bytes from a buffer and writes them to a destination, potentially updating a linked list structure.
- `call_two_subroutines`: Loads an address from offset 11112 of a structure in a6 into a0 and calls a subroutine, then loads an address from offset 11356 of a structure in a6 into a0 and calls another subroutine before returning.
- `process_linked_list_data`: Calls a subroutine, and if the result is non-zero, performs several memory operations including storing values to stack offsets, calling two subroutines, and finally performs an indirect jump.
- `check_list_condition`: Tests a byte at offset 88 of the structure in a0; if it is not zero, it compares a 32-bit word at offset 80 of the structure in a0 with a 32-bit word at offset 40 of the structure pointed to by a pointer at offset 4 of the structure in a0 and returns if the comparison condition is met.
- `copy_and_execute`: Copies data between memory locations using byte-by-byte operations, executes multiple indirect call lists, and performs conditional copying based on pointer comparisons.
- `save_registers_and_loop`: Saves two registers to specific offsets in a structure, stores a pointer from another register, clears a word value at a fixed offset, and then calls another routine before continuing with conditional logic.
- `execute_and_continue_2`: Calls another routine, calls another routine, checks if the result is zero and branches to an address if so, otherwise calls another routine, increments a word value at offset 196 of the structure in a6, then branches back to an address.
- `process_and_check`: Calls another routine, tests a word value at a fixed offset in a6, and returns immediately.
- `write_byte_to_offset`: Writes a byte value to a memory location calculated from two offsets and clears the next byte.
- `validate_and_accumulate`: Compares the input byte against character ranges, checks a word value, stores the input word on the stack, calls another routine with an address, moves a result to d1, retrieves the input from the stack, compares that result against a limit, and returns the original input.
- `tiny_cmp_rts_2`: Small routine of 2 instructions that compares d0 with d0, then returns.
- `process_buffer_data`: Processes data in a buffer, updates counters based on conditions, and handles particle buffer updates.
- `execute_sequence_with_counter`: Executes a sequence of operations with a loop counter, decrementing the counter and branching based on its value to control execution flow.
- `initialize_and_execute_2`: Stores the constant 15 at offset 3608 of the structure in a6, calls another routine, loads a pointer from a fixed location and branches to another address.
- `execute_indirect_calls`: Loads two words from a fixed offset in a6, calls another routine, loads an address from another fixed offset, calls another routine, adds the two loaded values and stores the result back to the first offset.
- `accumulate_and_flag`: Loads two words from a fixed offset in a6, calls another routine, loads an address from another fixed offset, calls another routine, adds the result to a value at a fixed offset, sets d0 to one, and branches to another location.
- `decrement_and_check_counter`: Decrements a counter at a fixed memory location, checks its value, and calls another routine when the counter reaches zero.
- `load_and_accumulate`: Loads a byte from memory through a pointer, checks if it's zero, and if not, accumulates it into a counter while preserving the original value in another register.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `insert_into_linked_list`: Inserts a structure into a linked list by updating pointers at offsets 0 and 4 of the structures involved and returns a count of elements traversed during the process.
- `call_subroutine_conditionally`: Calls a subroutine and, if the zero flag is not set, loads an address from an offset of the structure in a6 into a0 and calls another subroutine before returning.
- `test_condition_and_call_subroutine`: Calls a subroutine and, if the zero flag is not set, loads an address from an offset of 11356 in the structure pointed to by a6 into a0 and calls another subroutine before returning; otherwise it returns.
- `execute_three_subroutines_2`: Pushes a0 to the stack, restores it, and calls three different subroutines in sequence before returning.
- `process_callback_list`: Calls several subroutines with various pointers, then enters a loop that iterates through a linked list by comparing a pointer to its successor until the end is reached.
- `process_data_sequences`: Loads two different pointers into a0, calls a routine with a 16-bit value in d0 for each pointer, and branches to another location.
- `execute_sequence_of_calls_2`: Saves a0 to the stack, writes a 16-bit value to offset 3592 of a6, calls several routines with different d0 values, and finally increments a 16-bit word at offset 3594 of a6.
- `set_bits_with_offset`: Reads a byte from memory with an offset, then sets multiple bits in that byte using bitwise OR operations with fixed values.
- `calculate_and_update_structure`: Calls a library routine and a subroutine, then performs arithmetic on values at offsets 3530 and 3538 of a structure in a6, potentially updating offset 3540 and a pointer at offset 264 before branching or clearing a bit at offset 166.
- `execute_loop_calls`: Enters a loop that calls two different subroutines stored at offsets -1418 and -1438 relative to a6, continuing the loop as long as bit 0 of a byte at offset 166 of the structure in a6 is not set.
- `update_structure_flags`: Calls two subroutines and, if certain arithmetic conditions regarding values at offsets 3530 and 3538 of a structure in a6 are met, sets bit 1 of a byte at offset 20 of a structure in a0.
- `copy_and_call_routine`: Copies a 16-bit word from offset 3540 of a structure in a6 to offset 16 of a structure in a0, stores the value plus 32 at offset 18 of the structure in a0, and calls another routine after disabling interrupts.
- `fill_memory_with_ffff`: Calculates a memory range based on a 16-bit word at offset 3540 of the structure in a6 and a pointer at offset 264 of the structure in a6, then fills that range with 32-bit values of an address using a loop.
- `fetch_and_call_nested`: Reads a word from offset 10 of a structure in a0, calls another routine, and if the result is zero, calls two more routines before returning; otherwise it returns immediately.
- `execute_callback_sequence_2`: Iterates a loop based on a value from a table, calls a library function using a pointer at offset 204 of a6, updates a value at offset 172 of a6 to offset 184 of a6, and executes a series of subroutines based on conditional checks and library calls.
- `traverse_and_clear_list_2`: Calls a library function, and if the zero flag is set, iterates through a list of pointers, calling a subroutine for each, and clears bit 0 of a byte at offset 166 or 167 of a structure in a6 based on the results.
- `update_counter_and_sum`: Adds a 16-bit value from an offset of 144 in a structure to another 16-bit value at offset 224 in the same structure, then increments a 16-bit value at offset 184 if it is less than 6.
- `traverse_linked_list`: Follows a linked list starting from an offset of 316 in a structure, setting bit 1 of a byte at offset 5 of each element until the end of the list is reached.
- `traverse_linked_list_2`: Enters a loop that checks bit 1 of a byte at offset 20 of a structure, calls another routine if the bit is set, and updates a pointer from the structure to traverse a list.
- `update_linked_list_and_call`: Calls another routine, then uses a pointer from a structure in a0 to update a linked list by setting the second element of a structure to the first, setting the first element's pointer to the second, and finally calls a library routine with a value of 22 in d0.
- `update_structure_from_index`: Processes an index in register d0 to perform table lookups and updates a structure in a0 with various calculated values at offsets 8, 10, 12, and 14.
- `rotate_and_call_repeatedly`: Rotates the value in d0 left by 4 bits three times, calling another routine after each rotation.
- `transform_word_data`: Performs bitwise and arithmetic operations on a 16-bit value in d0, involving a bitwise AND, an XOR, a shift, and a division, then returns the result.
- `initialize_circular_list`: Sets up a circular linked list structure at an offset of 1780 in a structure by writing specific longwords and clearing a 16-bit value at offset 174.
- `process_table_and_execute_calls`: Calculates an offset into a table using a value from offset 184 of a6, stores a pointer to a table entry in offset 186 of a6, calls another routine, and if the result is not zero, stores that result in offset 3560 of a6, calls another routine, and if that result is not -4, clears a longword at a pointer from offset 3560 of a6, stores that pointer in offset 3588 of a6, and calls two library routines.
- `execute_callback_and_clear`: If a longword at offset 228 in a structure is not zero, it clears that longword and calls a function pointer located at an offset of -1490 from a structure.
- `execute_conditional_logic`: Calls two library routines, then if the zero flag is set, checks a byte at offset 166 of a structure in a6; if that byte is zero and a comparison between two values at offsets 3530 and 3538 of a6 results in a carry, it subtracts a calculated value from the value at offset 3530 of a6 and calls another routine.
- `increment_and_store_pointer`: Calls a function via a pointer at an offset of -1494 from a structure and stores the result incremented by 2 into a longword at offset 252 in a structure.
- `initialize_structure_offsets`: Writes the value 64 to offset 1048 of a structure in a0 and then sets several offsets within a pointer retrieved from offset 1082 of a0 to zero.
- `calculate_complex_value`: Performs multiple arithmetic operations and bit shifts on d0, d1, and d2, including conditional additions based on carry flags, to produce a concatenated result.
- `store_byte_and_branch`: Stores a byte from the address pointed to by a6 plus the offset in a1 into another memory location and branches to another routine.
- `update_entity_state`: Sets a byte at offset 21 of a structure in a5 to a value derived from offsets 190 and 194, calls another routine, and then clears bits 4 and 5 of the byte at offset 21 of a structure in a6.
- `update_entity_state_and_callbacks`: Checks bit 3 and bit 4 of a byte at offset 26 of a structure to determine state changes, then sets bits 7, 1, or 3 of a byte at offset 21 of a structure and clears bit 0 of a byte at offset 20.
- `dispatch_callback_pointers`: Selects a function pointer from a table and stores it into a structure at offset 236, 240, 244, or 248 based on bits in a byte at offset 21 of a0, then performs arithmetic on values from a0 and a1 to determine if it should set bit 0 of a byte at offset 20 of a0 and call several routines via pointers stored in a structure in a6.
- `calculate_and_dispatch_values`: Performs arithmetic on d1, d5, and d6, calculates a value for d0, and then calls three routines via pointers stored at offsets 248, 244, and 240 of a structure in a6.
- `setup_and_call_hardware_routine`: If d6 is less than 100, it calculates several values, stores them into a structure pointed to by a4, and calls a routine at an absolute address.
- `restore_registers_and_load_pointer`: Restores d0-d7 and a0-a4 from the stack and loads a longword from an offset of 252 in a structure into a2.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `prepare_address_and_branch`: Saves registers a0-a4 and d0-d7 to the stack, adds a longword from offset 4 of a1 to a0, adds 14080 to a0, and branches to another routine.
- `update_hardware_parameters`: Calls another routine, populates a structure pointed to by a4 with values from d2, d3, d5, and d7, and then calls a routine at an absolute address.
- `restore_registers_only`: Restores d0-d7 and a0-a4 from the stack and returns.
- `dispatch_with_offset_pointer`: Checks a byte at offset 161 of a structure in a6, and if it is zero, adds 14080 to a pointer in a0, calls another routine, and populates a structure at a4 before calling a routine at an absolute address.
- `test_bit_and_store`: Calls another routine, tests bit 13 of the word at offset 2 of a4, and if the bit is set, stores a byte at offset 162 of a structure in a6 before returning.
- `load_pointers_and_branch`: Calls another routine, loads a pointer from offset 260 of a6 into a1, calls another routine, loads a pointer from offset 264 of a6 into a1, and branches to another routine.
- `update_structure_data`: Calls two routines, populates a structure in a4 with values from d2, d3, and d5, and enters a loop that calls a function pointer and performs bitwise operations on a buffer.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `push_data_to_buffer`: If a 16-bit value at offset 16 of a structure is not zero, it decrements that value and copies d0, d3, and a0 into a buffer pointed to by an offset of 18 in the structure, then updates the buffer pointer.
- `check_dma_status`: Checks bit 6 of the DMA controller status register and returns if it is not set; otherwise it enters a loop that waits until bit 6 is set before returning.
- `execute_with_disabled_interrupts`: Saves the status register to the stack, disables interrupts by modifying the status register, calls another routine, restores the status register from the stack, and returns.
- `initialize_and_loop_structure`: Calls another routine, sets a longword at offset 108 of a4 to all ones and a word at offset 100 of a4 to 2544, then iterates through a list of structures starting at offset 256 of a6, setting values in a4 and calling a library routine and another routine within a loop.
- `initialize_structure_member`: Writes the word value 32768 to offset 16 of a structure in a0, clears the word at offset 22, and stores the resulting address at offset 18.
- `bitwise_or_multiple_tables_2`: Calculates offsets and pointers to perform bitwise OR operations from a source table into four separate destination pointers, using a loop that decrements a counter.
- `bitwise_or_multiple_tables`: Loops through a table to bitwise OR values from a source pointer into four destination pointers, then performs a final bitwise OR using a value from a global variable into those same four destinations.
- `compute_bitwise_logic_block`: Calculates a bitwise NOR of four longwords from specific offsets in a structure and stores the result into a destination pointer, repeating this process 567 times.
- `copy_eight_longwords`: Copies eight longwords from a source pointed to by a0 to a destination located at an offset from a6.
- `apply_bitmask_to_buffers`: Calculates an offset based on d1 and d2, then loops six times to bitwise-OR a byte from a table into three separate memory buffers at offsets determined by a0, a1, and a2.
- `push_and_modify_status_register`: Pushes the current status register onto the stack and sets the status register to the value 8960.
- `copy_data_and_call_function`: Copies 1154 words from a memory location to a destination buffer, then calls a function via a pointer in a0 and stores the return value in a global variable.
- `initialize_and_loop_data_2`: Clears a 16-bit word at offset 11552 of a structure in a6, initializes a structure at offset 11566 of a6 by zeroing bytes and words in a loop that runs 89 times, decrements a 16-bit word at offset 11536 of a structure in a6, calls another routine, modifies the status register, calls another routine, and calls a library function.
- `loop_increment_structure_bytes`: Loops 85 times, calling another routine to increment a byte at a specific offset within a structure pointed to by a calculated address, then clears bit 2 of a byte at an offset of a6.
- `loop_pointer_list`: Sets up a loop that runs 89 times, calling another routine with a pointer derived from a global variable and an offset, then increments the pointer by 8 each iteration.
- `increment_byte_conditionally`: Checks if a longword at offset 4 of a structure in a0 is non-zero and if the byte at the start of the structure is non-zero; if both are true, it increments the byte at the start of the structure, calls a subroutine, and then decrements the byte back.
- `process_conditional_pointer_list`: Checks if a longword at offset 4 of a structure in a0 is non-zero and if a word at offset 11554 of a6 is non-zero; if both conditions are met and the byte at a0 is zero, it clears a longword at offset 4 of a0 and calls another routine, otherwise it returns.
- `call_conditional_subroutine`: Stores a pointer from a0 into a global variable, checks if a word at offset 2 of that pointer is zero, and calls another routine or a routine at an offset from a6 depending on that result.
- `scan_string_and_call`: Iterates through a null-terminated string pointed to by a value at offset -1038 of a6, then calls a routine at offset -1531 of a6.
- `dispatch_callback_list`: Calls a library routine, moves a byte from the stack to offset 1 of a structure in a0, performs arithmetic on a word from the stack, calls another routine, and if a value in a structure in a6 is non-zero, enters a loop that calls another routine and updates a pointer list.
- `update_pointer_from_byte`: Calls another routine, checks bit 0 of a byte at offset 26 of a0, and if set, pushes a0 to the stack, calls this routine again, moves the value from the stack to a1, restores a0 from the stack, stores a1 at offset 4 of a0, checks a word at offset 11556 of a6, and returns.
- `populate_structure_from_data`: Clears a word in a structure in a6, calls a library routine and a subroutine, then populates a new structure with various bytes and words extracted from a source buffer using arithmetic and multiplication, before calling two more routines and decrementing a counter.
- `load_address_and_branch_4`: Loads a relative address into a0 and branches to it.
- `dispatch_conditional_callbacks`: Stores the current routine address and d0 into a structure in a6, calls another routine, and if d0 was zero, calls a routine at an offset from a6, then calls another routine three times.
- `execute_indirect_jump`: Loads a long value from offset 11560 of a6 into d0 and jumps to the address stored at offset 11560 of a6.
- `call_library_vector_1494`: Library stub: loads a library base from a global variable and calls the library function at offset minus 1494 of that base, returning its result to the caller.
- `call_library_vector_1498`: Library stub: loads a library base from a global variable and calls the library function at offset minus 1498 of that base, returning its result to the caller.
- `process_list_elements`: Calculates a routine address based on a byte from a0, then enters a loop that either pops four longwords from a stack and calls that routine or pops four words and calls it, storing the results in a structure.
- `combine_registers_with_inverted_mask`: Ors d1, d2, d3, and d4 with the bitwise inverse of a 255 mask in d0 and returns.
- `combine_registers_with_inverted_and_mask`: Ors d1, d2, and d3 with the bitwise inverse of the result of masking d4 with a 255 mask in d0 and returns.
- `combine_inverted_bitmasks`: Inverts the lowest 8 bits of a value in register d3 and performs a bitwise OR operation between the result and the values in registers d1, d2, and d4.
- `combine_masked_bitsets`: Performs a bitwise AND on two registers, inverts the result, and then performs a bitwise OR with two other registers to produce a final bitmask.
- `compute_bitwise_combination`: Performs a bitwise AND operation between two registers, inverts the result, and combines it with other register values using OR operations.
- `combine_and_invert_bits`: Combines bits from multiple registers through AND and OR operations, then inverts the final result to produce a combined bit pattern.
- `process_bit_combinations`: Processes bits from four registers by performing AND operations on pairs, inverts the results, and combines them with other register values using OR operations.
- `combine_masked_bits`: Performs a bitwise AND on three registers, inverts the result, and then performs a bitwise OR with a fourth register before returning.
- `combine_inverted_bitmask`: Inverts the lowest 8 bits of a value in register d1 and performs a bitwise OR operation with the values in registers d2, d3, and d4 before returning.
- `compute_combined_bits`: Combines bits from multiple registers through AND and OR operations, then inverts the result to produce a final combined bit pattern.
- `combine_bitmask_flags`: Performs a bitwise logical operation to combine several values by inverting the result of a bitwise AND between two registers and then ORing that result with two other registers.
- `apply_bitmask_logic`: Performs a bitwise AND across three registers, inverts the result, and then applies a bitwise OR with a fourth register before returning.
- `combine_logical_bits`: Computes a bitwise result by performing a bitwise NOT on the result of ANDing d1 and d2 with 255, then ORing that with d3 and d4 and returns it in d0.
- `combine_logical_bits_alt`: Computes a bitwise result by performing a bitwise NOT on the result of ANDing d1, d2, and d4 with 255, then ORing that with d3 and returns it in d0.
- `combine_logical_bits_alt2`: Computes a bitwise result by performing a bitwise NOT on the result of ANDing d1, d2, and d3 with 255, then ORing that with d4 and returns it in d0.
- `invert_all_and_bits`: Computes a bitwise result by ANDing d1, d2, d3, and d4 with 255, performing a bitwise NOT on the result, and returning it in d0.
- `iterate_and_call_function`: Stores a pointer from a0 into offset 11562 of a6, then iterates through a list of pointers in a1, calling another routine for each non-zero pointer, and finally calls a library routine using a value derived from a byte at offset 1 of a structure in a0.
- `execute_conditional_call`: Checks if a longword at offset 4 of a structure in a0 is non-zero, and if so, calls a function pointer located at that address before calling another routine.
- `execute_library_calls`: Loads a word from offset 22 of the structure pointed to by a0 into d0, calls a function pointer at offset -1490 of a6 using a0 as an argument, then calls the same function pointer again with d0 set to 30 and returns.
- `branch_to_offset`: Loads the address of a value at an offset from a6 into a1 and branches to another routine.
- `insert_into_linked_list_2`: Checks bit 7 of a byte at offset 21 of a structure in a0; if bit 7 is clear, it clears a word at offset 8 of a structure in a1, traverses a linked list starting at offset 208 of a6 until a word at offset 2 of a node is not less than a word at offset 2 of a0, and then inserts the structure in a0 into that list.
- `initialize_structure_fields`: Sets a word at offset 8 of a structure in a0 to 100, clears words at offsets 10, 12, and 14, sets bytes at offsets 21 and 22 to 0, clears a word at offset 16, and sets a word at offset 18 to 256.
- `traverse_and_process_list`: Iterates through a linked list starting at offset 208 of a6, calling another routine for each element, and then calls a final routine after restoring two values from the stack.
- `reset_list_pointers`: Clears a word at offset 8 of a structure at offset 208 of a6, then sets the word at offset 4 of that structure to point to itself and the word at offset 8 of a6 to point to that same structure.
- `calculate_offset_address`: Masks d0 with 511, shifts the result left by 3, and returns a pointer to a location on the stack at offset 11566 plus the calculated value.
- `fetch_nested_pointer`: Masks d0 with 511 and shifts it left by 3 to index into a table on the stack, loads a pointer from that table, and if not null, uses a modified d0 to index into a second table at the location of that pointer to return a new address in a0.
- `set_structure_fields_and_call`: Disables interrupts, calls another routine, and if the result is not zero, stores a longword in offset 14 of a structure in a0, a word in offset 10 of a0, and calls another routine before restoring interrupts and returning.
- `process_and_clear_list`: Calculates a value from d0, calls a library routine, and if the result is not zero, writes it to offset 12 of a structure, sets bytes at offsets 8 and 9 to zero, clears offset 10, and then clears a sequence of longwords starting at offset 14 using a loop.
- `call_library_via_offset`: Calculates a value based on a word at offset 12 of a structure in a0 and jumps to a library routine using that value.
- `load_pointer_and_branch`: Loads a longword from an offset of 11092 from the structure in a6 into a1, then branches to another routine.
- `insert_sorted_linked_list_node`: Disables interrupts, traverses a linked list starting from a pointer in a global table until a word at offset 10 of a node is no longer less than a word at offset 10 of the node in a0, then swaps the pointers to insert the node from a0 into the list.
- `swap_list_pointers`: Disables interrupts and swaps the pointers stored at offset 0 and offset 4 of two linked structures.
- `modify_status_and_call`: Sets bit 0 of a byte at offset 8 of a structure in a0, then checks bit 1 of a byte at offset 9; if set, it calls two routines before returning, otherwise it branches to another routine.
- `load_address_to_a0`: Loads a longword from an offset of a table into a0.
- `traverse_linked_list_and_call`: Disables interrupts, then traverses a linked list by loading a pointer from the structure in a0 and calling another routine for each element until a word at offset 10 of the structure equals negative one, then restores interrupts and returns.
- `prepare_pointer_and_call`: Loads a value from an offset of a6 into a0, calls another routine, and then loads a different value from an offset of a6 into a0.
- `initialize_circular_list_2`: Writes a word of all ones to offset 10 of a structure in a0, then sets the pointers at offset 0 and offset 4 of that structure to point to itself.
- `update_table_entry`: Calls a routine, and if the result is non-zero, writes a word to offset 10 of a structure, calculates a table index, updates a table entry, and calls another routine.
- `invert_and_call`: Inverts the bits of a 16-bit word in d0 and calls another routine, then inverts the bits of d0 again before returning.
- `transform_and_call_twice`: Negates a 16-bit word in d1, adds 256 to it, performs two successive bitwise left rotations of 8 and 4 bits on d0, and calls another routine between the rotations.
- `configure_hardware_and_interrupts`: Modifies bits in hardware registers, writes several bytes to specific hardware addresses, updates a global pointer, and sets two longwords in hardware registers before returning.
- `call_helper_twice`: Calls another routine twice in succession.
- `invoke_status_update`: Calls another routine that updates a status value and then continues execution into the next routine without returning.
- `call_and_branch_to_helper`: Calls another routine and then performs a branch to that same routine.
- `update_global_offset`: Saves registers, reads a word from a hardware register, adds it to a global variable at an offset, and sets a pointer in a structure using a value from another structure.
- `decrement_and_update_status`: Decrements a 16-bit word at offset 4 of a structure in a5 if it is non-zero, stores the value of a7 at offset 8 of that structure, and if a comparison between a3 and a4 minus 16 passes, sets bit 0 of a hardware register, writes 8192 to offset 156 of a3, and performs an exception return.
- `initialize_sound_pointers`: Clears a word at a global address, calls another routine twice to store results at offsets 10774 and 10780 of a structure in a6, calls a library routine with 1072 in d0, and calls another routine before branching.
- `loop_and_shift_value`: Writes a constant to offset 6 of a structure pointed to by a value at offset 4258 of a6, then enters a loop that calls another routine and shifts d0 right by one bit until d0 is zero.
- `execute_library_sequence`: Calls four library routines in sequence, passing a value from the first call to the third call.
- `double_and_branch_on_result`: Multiplies the value in d0 by two twice and calls another routine, then branches to a different location if the zero flag is not set.
- `compare_structure_words`: Loads a pointer from an offset of a6, compares words at offset 4 of two different structures, and if they are equal, compares a word from the second structure with d0 before returning.
- `double_add_and_call`: Adds d0 to itself twice, calls another routine, and branches if the result is non-zero.
- `load_and_branch_with_pointers`: Loads a pointer from an offset of a6 into a1, sets a1 to point to an offset of 268 from that pointer, sets a2 to point to the same offset from the new a1, and branches to another routine.
- `configure_dma_and_jump`: Disables interrupts, writes d0 to offset 4 of a structure, saves d1 and d2 to that structure, writes an extended word to a hardware register, and jumps to an address stored in a table.
- `clear_and_update_values`: Extends a 16-bit word from an offset of a5 into d0, stores the result at an offset of 150 in a3, clears a 16-bit word at offset 4 of a5, sets a 16-bit word at offset 168 of a4 to zero, and calls another routine.
- `compare_and_return`: Compares d0 to 160 and branches to another routine if d0 is less than 160; otherwise it returns.
- `execute_sequential_calls`: Calls another routine four times, passing a different word value in d1 each time.
- `load_constant_and_branch`: Loads 100 into d0, loads a relative address into a0, and branches to another routine.
- `perform_masked_arithmetic`: Calls another routine, calls another routine, and then performs a bitwise AND between d0 and 7 before adding 771 to the result in d1.
- `load_constant_and_branch_2`: Loads 60 into d0, loads a relative address into a0, and branches to another routine.
- `call_nested_routines`: Calls another routine and then calls another routine.
- `execute_indirect_jump_3`: Calls another routine, performs bitwise operations on d0 and d1, loads 50 into d0, loads a relative address into a0, and performs an indirect jump using a3.
- `initialize_and_call_subroutines`: Calls another routine, populates a structure at offset 160 of a4 with various values from a6 and a5, calls another routine, resets values in the structure, calls another routine, and then enters an infinite loop by branching to another routine.
- `load_constants_to_d1_and_call_routine`: Loads four consecutive 16-bit constants into register d1 and calls another routine after each of the first three assignments.
- `load_constant_and_branch_3`: Loads 127 into d0, loads a relative address into a0, and branches to another routine.
- `initialize_and_execute`: Calls a status update routine, initializes several memory locations with specific values, and then branches to another routine for further processing.
- `indirect_jump_with_setup`: Calls another routine, loads a byte and word into d0 and d1 respectively, loads an address from a fixed offset relative to program counter, then jumps to a3 register.
- `update_and_process_loop`: Updates a status value, initializes memory locations with predefined data patterns, processes a loop that modifies registers based on bit tests, and eventually calls a clearing routine.
- `setup_and_indirect_jump`: Calls another routine, loads a byte and word into d0 and d1 respectively, loads an address from a fixed offset relative to program counter, then jumps to a3 register.
- `process_and_compare_values`: Updates a status value, initializes memory locations with predefined data patterns, processes a decrementing loop that compares values against a threshold, and branches to a clearing routine when the condition is met.
- `jump_via_indirect_register`: Calls another routine, sets d0 to 10, d1 to 1500, and d2 to 64, then performs an indirect jump using the address in a3.
- `populate_and_loop_data`: Calls another routine, populates a structure at offset 160 of a4 with a sequence of longwords starting from a pointer derived from a5, then enters a loop that calls another routine while decrementing values at offsets 0 and 2 of the structure in a5.
- `setup_and_execute`: Loads a specific address into a3 register, calls a routine with a relative offset, then loads another address into a3 register.
- `indirect_jump_with_parameters`: Loads a byte, another byte, and a word into d0, d1, and d2 respectively, loads an address from a fixed offset relative to program counter, then jumps to a3 register.
- `call_subroutine_and_load`: Loads a relative address into a3, calls another routine, and then loads another relative address into a3.
- `jump_to_indirect_address`: Loads three constants into d0, d1, and d2, then jumps to an address held in a3.
- `update_and_loop`: Updates a counter and performs a loop that modifies values in a data structure while decrementing the counter until it reaches zero.
- `setup_and_branch`: Loads a byte, another byte, and a word into d0, d1, and d2 respectively, loads an address from a fixed offset relative to program counter, then branches to another location.
- `copy_and_increment`: Copies data from a table into a memory area, clears part of that area, initializes a counter, and increments it until reaching a limit.
- `jump_via_indirect_register_scaled`: Calls another routine, sets d0 to 20, d1 to 32, and d2 to 1000, then performs an indirect jump using the address in a3.
- `process_scaled_data_loop`: Calls another routine, populates a structure at offset 160 of a4 with a sequence of longwords, then enters a loop that performs an arithmetic right shift on a word from a5, adds the result to offset 2 of a5, calls another routine, and decrements offset 0 of a5.
- `setup_jump_parameters`: Calls another routine, loads 20 into d0, 64 into d1, 1000 into d2, and loads a relative address into a0 before performing an indirect jump using a3.
- `load_and_shift`: Loads predefined long values into a memory location, updates status flags, performs bit shifts on a counter, and decrements the counter in a loop.
- `setup_masked_data_parameters`: Calls another routine, loads 60 into d0, 150 into d1, and loads a relative address into a0 before performing an indirect jump using a3.
- `process_masked_data_loop`: Calls another routine, populates a structure at offset 160 of a4 with a sequence of longwords, then enters a loop that checks bit 2 of a word from a5, performs bitwise operations on that word, adds it to a value from a5, calls another routine, and decrements offset 2 of a5.
- `setup_scaled_data_parameters`: Calls another routine, loads 20 into d0, 64 into d1, 200 into d2, and loads a relative address into a0 before performing an indirect jump using a3.
- `process_scaled_data_decrement_four`: Calls another routine, populates a structure at offset 160 of a4 with a sequence of longwords, then enters a loop that performs an arithmetic right shift by two on a word from a5, adds the result to offset 2 of a5, calls another routine, and decrements offset 4 of a5.
- `setup_jump_parameters_alt`: Calls another routine, loads 40 into d0, 64 into d1, and loads a relative address into a0 before performing an indirect jump using a3.
- `count_and_compare`: Initializes a stack word, performs bitwise operations on it, compares against a counter value, and executes helper routines based on comparison results.
- `load_and_call_subroutines`: Calls another routine, loads 50 into d1, 2468 into d2, calls another routine, loads 90 into d1, and loads 2259 into d2.
- `load_constant_and_jump`: Loads 80 into d0, loads a relative address into a0, and performs an indirect jump using a3.
- `initialize_and_update_structures`: Calls another routine, populates a structure at offset 160 of a4 with four longwords and sets values at offsets 164 and 168, then enters a loop that calls another routine while decrementing a value derived from a 16-bit word at offset 2 of a5, followed by a second loop that calls another routine while decrementing a value in d0 from 48 down to zero.
- `call_subroutine_multiple_times`: Calls another routine four times, passing different word values in d1 during each call.
- `load_address_and_branch_2`: Loads the value 127 into d0, loads a relative address into a0, and branches to another routine.
- `initialize_and_increment_structure`: Calls another routine, stores a pointer at offset 160 of a4, sets several values at offsets 164, 166, 168, and 150 of a4 and a3, clears a 16-bit word at offset 2 of a5, calls another routine, and increments a 16-bit word at offset 2 of a5.
- `update_and_clear_structure_values`: Copies a 16-bit word from a structure into a global variable, clears a 16-bit word at offset 4 of that same structure, and clears a 16-bit word at offset 168 of another structure before branching to another routine.
- `loop_with_parameters`: Sets up multiple word values in d1 register and calls a routine with different parameters in a loop structure.
- `setup_and_call`: Initializes a counter with a specific value and prepares a memory address for data processing before invoking another routine.
- `initialize_and_repeat`: Sets up initial values in memory locations, stores a specific constant, and calls a repeated helper function before clearing state variables.
- `process_and_jump`: Updates status flags, performs bitwise operations on counter values, and executes an indirect jump through a pointer in register a3.
- `decrement_and_iterate`: Updates status flags, performs bitwise operations on counter values, decrements counters, and continues looping until both counters reach zero.
- `initialize_and_jump`: Initializes a counter to zero, performs iterative operations with incrementing and decrementing values, and executes an indirect jump through a pointer in register a3.
- `increment_and_decrement`: Initializes a counter to zero, performs iterative operations with incrementing and decrementing values, and calls helper functions based on counter conditions.
- `process_and_dispatch`: Calls a routine with a specific offset, loads a word value into d0 register, calls another routine, loads addresses into a3 register and calls routines.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `load_and_dispatch`: Loads a specific value into a register and performs an indirect jump through a pointer in register a3 to execute a function from a table.
- `process_and_call`: Processes data from a table by shifting values, stores the result in memory, calls a helper function, and decrements a counter until it reaches zero.
- `setup_loop_parameters`: Calls another routine, loads 50 into d0, 256 into d1, 96 into d2, and loads a relative address into a0 before performing an indirect jump using a3.
- `update_and_loop_values`: Calls another routine, clears three longwords starting at offset 12 of a5, then enters a loop that calls another routine while updating values at offsets 166, 168, and 164 of a4 and modifying a 16-bit word at offset 0 of a5, finally performing a final loop that decrements a 16-bit word at offset 2 of a5 until it reaches zero.
- `execute_and_continue`: Calls a helper routine, loads data from memory locations, and continues execution into the next routine without returning.
- `set_parameters_and_jump`: Loads specific values into registers and performs an indirect jump through a pointer in register a3.
- `process_and_continue`: Calls a helper routine, loads data from memory locations, and continues execution into the next routine without returning.
- `configure_and_jump`: Loads specific values into registers and performs an indirect jump through a pointer in register a3.
- `call_helper_twice_2`: Calls a helper routine twice sequentially and then continues execution into the next routine without returning.
- `update_and_process_values`: Updates multiple values in a data structure, performs arithmetic operations on registers, and repeatedly calls a status update routine while decrementing a counter until it reaches zero.
- `initialize_and_call`: Loads an address into a3 register, sets a word value in d1 register, calls a routine with a relative offset, loads another address into a3 register and sets another word value in d1 register.
- `load_and_jump`: Loads a 16-bit value into a register, calculates an address using a table, and jumps to that location.
- `adjust_and_loop_values`: Adjusts values in a data structure based on bit shifts, performs conditional comparisons with specific thresholds, and repeatedly calls a status update routine while modifying a counter.
- `load_and_execute_table_entry`: Loads an address from a specific location, sets register values, and jumps to another address through a3 register to execute a table entry.
- `jump_to_table_entry`: Loads an address from a specific location into a0 register, sets values in d0 and d1 registers, then jumps to an address through a3 register.
- `update_and_loop_2`: Updates multiple values in a data structure, performs arithmetic operations on registers, and repeatedly calls a status update routine while decrementing a counter.
- `transfer_and_clear_word`: Copies a 16-bit word from an offset of 6 in a structure pointed to by a5 into a 16-bit word at an offset of 150 in a3, clears a 16-bit word at offset 4 of the structure in a5, and then jumps to another routine.
- `setup_jump_parameters_short`: Calls another routine, loads a relative address into a0, and loads 20 into d0 before performing an indirect jump using a3.
- `call_helper_three_times`: Sets up parameters for a helper routine, calls it three times with different values, and then continues execution into a clearing routine.
- `call_library_with_interrupt_control`: Saves the status register, disables interrupts, calls a subroutine, calls a library function with d0 set to 100, and if the zero flag is not set, stores two values into a structure in a0 before restoring the status register and returning.
- `handle_library_call`: Prepares parameters for a library call, executes the call with interrupt control, processes the result, and updates global variables based on the outcome.
- `branch_to_offset_3`: Performs a relative branch to a nearby instruction.
- `iterate_and_copy_differences`: Calls a routine to populate a structure at offset 160 of a4, calls another routine, then enters a loop that increments a pointer at offset 280 of a5 by 2 and checks if the word at that pointer is non-zero before repeating.
- `calculate_and_copy_differences`: Calls another routine, populates a structure at offset 160 of a4, and enters a loop that calculates differences between bytes from a table and a pointer-based source, storing the results into a structure at offset 12 of a5, then calls another routine and decrements a 16-bit word at offset 0 of a5 until it reaches zero.
- `repeat_helper_count_times`: Calls a helper once for each unit of a 16-bit count argument in d0, counting down until zero.
- `invert_and_branch`: Loads a 32-bit constant into d7, loads a longword from the pointer in a0 into d6, inverts the bits of d6, and branches to another routine.
- `store_swapped_words`: Loops through a count in d0, swaps the high and low words of a value in d6, and stores the result at the pointer in a0.
- `validate_and_branch`: Subtracts a constant from a register value, compares it with another constant, and branches to a different routine if the condition is met.
- `indirect_jump_dispatch`: Uses a register value to index into a table of addresses and performs an indirect jump to one of them, with conditional logic affecting which address is selected.
- `execute_buffer_logic`: Sets the sign bit of a byte at an offset from a6, calls another routine, and then performs a relative branch.
- `copy_word_pairs`: Stores two 16-bit values from d0 and d1 into four consecutive 16-bit locations at offsets 3592, 3594, 3596, and 3598 from a6.
- `store_word_offset`: Stores a 16-bit value from d0 into a location at offset 3620 from a6.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a1)+, then returns.
- `execute_indirect_jump_2`: Extends d0 to a word, calls another routine, loads a pointer from an offset of a6 into a0, and performs an indirect jump using that pointer.
- `parse_ascii_command_buffer`: Processes a character from a buffer to update various numeric values in a structure; it converts three-digit ASCII numbers into 16-bit integers, updates single-digit values, increments a pointer in a buffer, or modifies specific 16-bit offsets by adding constant values.
- `push_pc_relative_address`: Pushes the address of a label into the stack.
- `store_pointer_offset`: Loads a 32-bit pointer from the stack and stores it at offset 3622 from a6.
- `process_buffer_and_update_count`: Iterates through a buffer to calculate a sum based on values, updates a 16-bit word at offset 3596 of a6, and then iterates through the buffer again to call another routine for values greater than 16 or store values less than 16 into an offset of a6.
- `fetch_table_value`: If the byte in d0 is greater than 31, it fetches a 16-bit word from a table at a fixed offset using d0 shifted left by 4 as an index; otherwise it returns 0.
- `interleave_memory_blocks`: Loops 43 times to move 32-bit words from a source pointer to a destination pointer, clearing the source words to zero in the process.
- `convert_char_to_upper`: Checks if a byte in d0 is between 97 and 122 inclusive; if so, it adds 224 to the value, otherwise it returns.
- `load_pointer_and_branch_2`: Loads a relative address into a3 and branches to another routine.
- `execute_indirect_calls_from_list`: Saves a0 and a3, calls a routine using a pointer loaded from a table, restores the registers, and iterates through a list of bytes in a0, calling another routine for each non-zero byte.
- `set_d7_and_branch`: Sets d7 to 5 and branches to another routine.
- `load_pointer_and_branch_alt`: Clears d7, loads a relative address into a3, and branches to another routine.
- `initialize_callback_and_counters`: Loads a function address into a3, then calls another routine five times with d2 set to 10000, 1000, 1000, 100, 10, and 1 respectively, before calling it once more with d1 set to d0 and d2 set to 10000.
- `execute_conditional_callback`: Performs a loop to subtract d2 from d1, then calls a function pointed to by a3 if certain conditions regarding the loop count and d1 are met.
- `update_particle_buffer`: Calculates a bitmask and uses it to perform bitwise operations on three longword arrays via a loop.
- `allocate_and_configure_hardware`: Disables interrupts, calls two routines to allocate memory of size 384 and stores the pointers at offsets 3600 and 3604 of a6, calls several other routines using pointers from a6, and writes values to the hardware registers at a fixed address.
- `execute_multiple_subroutines`: Calls two routines, stores a pointer at offset 3544 of a6, and then performs six consecutive calls to another routine, each time passing a different longword in d0 and a different byte count in d1.
- `setup_memory_pointers`: Saves the status register to the stack, disables interrupts, loads three pointers from a structure in a6 into a0, a1, and a2, restores the status register, and calls three separate routines using a1 and a2 as arguments.
- `clear_memory_block`: Loops 1407 times to clear 32-bit words at the address pointed to by the pointer stored in a0.
- `allocate_and_link_buffers`: Calls a routine multiple times to allocate memory blocks of various sizes and stores the resulting pointers into a structure at a6 and links them together.
- `update_sorted_value`: Calculates a new value based on a word from a structure, compares it to a value at offset 10 of another structure, and if they differ, updates that value and calls three routines before returning.
- `configure_hardware_and_tables`: Saves the status register, disables interrupts, calls another routine, and if a bit in the interrupt mask is set, performs several calculations and calls three other routines before writing a series of longwords to a destination pointed to by a0, then writes values to custom hardware registers and restores the status register.
- `write_interleaved_data`: Runs a loop four times, writing a word from d1 and a word from the high half of d0 to a buffer at a0, then increments d1 by 4 and adds 3700 to d0.
- `write_interleaved_data_alt`: Runs a loop eight times, writing a word from d1 and a word from the high half of d0 to a buffer at a0, then increments d1 by 4 and adds 552 to d0.
- `process_and_store_data_loop`: Enters a loop that runs 16 times, writing a value to a destination pointed to by a0, and for each iteration, calls one of two routines depending on whether values at offsets 11166 and 11170 of a6 are non-zero, then stores the result at a0 and increments the value written to a0 by 2.
- `traverse_and_process_lists`: Disables interrupts, retrieves two pointers from a6, compares values from these pointers, and enters a loop that traverses a linked list, performing bitwise operations and calling routines based on specific value ranges and non-zero checks.
- `copy_linked_list_data`: Loads three pointers from a table at a6 plus offsets 100, 104, and 108, then runs a loop 13119 times copying a longword from a source pointer to two destination pointers and incrementing them.
- `execute_callback_sequence`: Calls a routine at an offset from a6, loads a pointer from a structure in a6, and then calls another routine four times before calling a final routine at a different offset from a6.
- `call_function_repeatedly`: Runs a loop 40 times, calling a function at an offset from a6 with the value in a0 as an argument, and increments a0 by 44 each iteration.
- `tiny_movea_move_addq`: Small routine of 3 instructions that copies (a7) to a0, then copies (a0) to d0, then adds 2 to (a7).
- `process_pointer_condition`: Calls another routine, checks if a longword at offset 4 of the address in a0 is non-zero, and if it is zero, pushes a0 to the stack, calls another routine, and restores a0 from the stack before returning.
- `increment_pointer_target`: Calls another routine and then increments the byte at the address returned in a0.
- `increment_stack_pointer`: Copies the value at the current stack pointer to a0, reads the word at that address into d0, and adds 2 to the stack pointer.
- `decrement_pointer_target`: Calls another routine and then decrements the byte at the address returned in a0.
- `call_function_conditionally`: Checks a byte at offset 165 of a structure in a6; if non-zero, it calls a function at an offset from a6 in a loop until the byte is zero, otherwise it calls the function once.
- `tiny_moveq_2`: Small routine of 1 instruction that loads 1 into d0.
- `loop_until_zero`: Calculates a count from a value at an offset from a6, then enters a loop that calls another routine until the count reaches zero.
- `push_word_and_branch`: Pushes a word from d0 onto the stack and branches to another location.
- `execute_jump_sequence`: Calls another routine, decrements a value on the stack, and if the result is not negative, continues a loop; otherwise, it performs two jumps to addresses calculated from a6.
- `execute_three_subroutines`: Calls three consecutive subroutines and then branches to another location.
- `load_values_and_call`: Copies a word from offset 3494 of a structure into d6 and d7, adds 256 to d7, loads a pointer from offset 11289 of a structure into a0, calls another routine, and finally loads a pointer from offset 11468 of a structure into a0.
- `process_linked_list_nodes`: Iterates through a list of structures, performing different operations such as clearing fields, updating pointers, or calculating new values based on bitwise checks and comparisons.
- `find_list_end_and_initialize`: Traverses a list of structures until a null pointer is found, increments a global variable, and then initializes the new node with specific values and calls another routine.
- `store_allocated_pointers`: Calls another routine and stores the resulting pointer at offset 11289 of a structure, then calls another routine and stores that resulting pointer at offset 11468 of a structure before returning.
- `initialize_structure_array`: Allocates a block of memory, clears the first word, calls another routine to initialize a sub-structure, and then loops to initialize several subsequent structures in an array.
- `insert_into_linked_list_3`: Stores a value from a5 into a structure at offset 308 of a0, then traverses a linked list starting at offset 312 of a5 to insert a0 into the list and clears offset 316 of a0.
- `remove_from_linked_list`: Checks if a value at offset 308 of a5 is non-zero, then traverses a linked list to find a match for a5 and, if found, updates a pointer and clears offsets 308 and 316 of a5.
- `load_address_and_branch`: Loads an address from an offset of 316 of a structure in a5 into a1 and branches to another routine.
- `traverse_and_clear_list`: Loops through a linked list until a pointer in a1 matches a0, then writes a longword from offset 316 of a0 to the list, and clears offsets 308 and 316 of a0.
- `clear_linked_list_elements`: Traverses a linked list starting at offset 312 of a5, clearing the word at the current pointer and offset 308 of the pointed-to structure in a loop.
- `tiny_moveq_3`: Small routine of 1 instruction that loads 100 into d0.
- `clear_structure_fields_4`: Disables interrupts, calls another routine, and if the zero flag is not set, clears several 32-bit words at offsets 320, 332, and 344 of a structure in a0, sets a byte at offset 397 of a0 to zero, and copies a word from offset 202 of a structure in a6 to offsets 8 and 12 of a0.
- `store_routine_pointer`: Sets d0 to 100, calls another routine, branches, calls another routine, and stores a relative address into offset 542 of a structure in a0.
- `load_constant_hundred`: Loads the value 100 into register d0.
- `loop_and_call_subroutine`: Saves d0 and a0, calls another routine, and if the zero flag is not set, calls another routine, restores d0 and a0, and branches back to the start of the routine.
- `load_constant_into_d0`: Loads the decimal value one hundred in a single instruction into register d0.
- `initialize_entity_structure`: Allocates a new structure by calling a library function, copies multiple longwords and words from an existing structure into the new one, initializes several function pointers and constants, and performs a series of calls to subroutines using offsets from the new structure.
- `clear_status_bytes`: Sets the byte at offset 16 of the structure in a0 to 0 and clears the byte at offset 17 of the same structure.
- `execute_sequence_of_calls`: Calls another routine, calls another routine, sets d0 to 546, and branches to another location.
- `load_constant_one`: Loads the value 1 into register d0.
- `process_entity_list_node`: Adds a 16-bit value from offset -66 of a structure in a6 to d0, pushes d0 to the stack, and enters a loop that calls another routine if a comparison between a value at offset -66 of a6 and the original d0 value is not met, finally calling a routine at an offset from a6.
- `push_d0_and_branch`: Pushes the word in d0 onto the stack and branches to another routine.
- `process_entity_list_node_conditional`: Calls another routine, and if the zero flag is not set, decrements a value on the stack and calls another routine if the decremented value is not zero, otherwise it calls a routine at an offset from a6.
- `check_zero_flag_and_return`: Calls another routine and returns if the zero flag is set.
- `update_entity_position_and_state`: Updates a linked list of entity coordinates by traversing it and adding offset values, then calculates new bounding box or position values and updates various status flags and pointers within a structure.
- `call_conditional_function`: Compares several 16-bit values from a structure in a5 and a global variable in a6 against each other and calls a function pointer from a structure in a5 if certain range conditions are met.
- `dispatch_callback_flags`: Checks a bitmask formed by two 16-bit values at offsets 506 and 508 of a structure in a5, calls various function pointers based on specific bits, and clears the value at offset 506 of the structure before returning.
- `set_first_callback`: Stores the 32-bit value from a0 into offset 510 of a structure in a5 and sets bit 0 of the 16-bit word at offset 508 of that structure.
- `set_second_callback`: Stores the 32-bit value from a0 into offset 518 of a structure in a5 and sets bit 1 of the 16-bit word at offset 508 of that structure.
- `set_third_callback`: Stores the 32-bit value from a0 into offset 526 of a structure in a5 and sets bit 2 of the 16-bit word at offset 508 of that structure.
- `call_update_structure_field`: Calls another routine that copies a 32-bit value to offset 522 of a structure pointed to by a6 and sets bit 4 of a 16-bit word at offset 508 of that same structure.
- `set_fourth_callback`: Stores the 32-bit value from a0 into offset 514 of a structure in a5 and sets bit 3 of the 16-bit word at offset 508 of that structure.
- `update_structure_field`: Copies a 32-bit value from a register to an offset of 522 in a structure pointed to by a6 and sets bit 4 of a 16-bit word at offset 508 of that same structure.
- `store_and_set_bit`: Stores a pointer value in a global variable and sets bit 5 of a word at offset 508 of another global variable.
- `clear_bit_one`: Clears the least significant bit of a 16-bit word at offset 508 in a structure pointed to by a5.
- `clear_bit_two`: Clears the second least significant bit of a 16-bit word at offset 508 in a structure pointed to by a5.
- `clear_bit_three`: Clears the third least significant bit of a 16-bit word at offset 508 in a structure pointed to by a5.
- `clear_bit_five`: Calls another routine, then clears the fifth least significant bit of a 16-bit word at offset 508 of a structure pointed to by a5 before returning.
- `clear_bit_four`: Clears the fifth least significant bit of a 16-bit word at offset 508 in a structure pointed to by a5.
- `clear_bit_in_word`: Clears bit 5 of a word at offset 508 of a global variable.
- `update_scaled_value`: Saves a 16-bit word to the stack, loads two 16-bit words from offsets 320 and 324 of a structure into d2 and d3, calls another routine, and then performs arithmetic to update a 16-bit word at offset 358 of the structure based on the result and a value from offset 359.
- `multiply_table_value`: Masks a 16-bit word at offset 358 of a structure, calls another routine, and then stores two 32-bit products into offsets 332 and 336 of the structure.
- `calculate_scaled_value`: Performs arithmetic on four 16-bit values to calculate a result, uses a loop to right-shift values until they are below a threshold, and fetches a byte from a table using the results to return a processed 16-bit value.
- `fetch_table_value_2`: Uses the lower byte of a register to index into a table via a calculation involving an offset and a bitwise mask, then returns the 16-bit value found at that location.
- `initialize_and_call_stack`: Initializes several fields in a structure at offset 380 of a5 using values from the stack, then performs a loop to pop values from the stack before jumping to a pointer retrieved from the stack.
- `load_offset_address_and_branch`: Loads an address from an offset of 422 of the structure pointed to by a5 into a0 and branches to another routine.
- `process_linked_list_and_call`: Checks a byte at offset 524 of a structure, updates a 16-bit value at offset 518, and enters a loop that traverses a linked list of pointers, calling a routine at each node until a terminator is reached.
- `store_dual_word`: Stores a 16-bit value from a register into two consecutive 16-bit locations at offsets 10 and 12 of a structure pointed to by a0.
- `decrement_word_if_nonzero`: Checks a 16-bit word at offset 4 of the structure in a0; if it is not zero, it decrements that word by 1 and loads the address at offset 0 of the structure into a1 before returning.
- `add_word_to_offset`: Adds a 16-bit word from d0 to a 16-bit word at offset 14 of the structure in a0 and returns.
- `store_word_at_offset`: Stores a 16-bit value from a register into a word at offset 14 of a memory address in another register.
- `store_word_and_pointer`: Stores a 16-bit word from d0 at offset 4 of the structure in a0 and then stores the 32-bit value from a1 into the address pointed to by a0.
- `call_subroutine_and_clear_byte`: Swaps the contents of registers a0 and a2, calls a subroutine via an offset from a6, swaps the contents of a0 and a2 back, and sets a byte at offset 16 of the structure pointed to by a0 to zero before returning.
- `set_bit_in_byte`: Performs a bitwise OR operation between a byte value and a byte at offset 17 of a memory address in another register, storing the result back to that location.
- `clear_bit_mask`: Clears specific bits in a byte value using a bitwise AND operation with a negated mask and stores the result back to memory.
- `load_word_from_stack`: Loads the address from the stack into a0, moves the 16-bit word at that address into d0, and increments the stack pointer by 2.
- `store_word_to_offset`: Stores a 16-bit word from d0 into a 16-bit word at offset 462 of the structure in a5.
- `copy_nested_values`: Loads a 16-bit word from offset 494 of a structure into d0, calls another routine, and then copies two 16-bit words from offsets 16 and 18 of the address in a0 to offsets 500 and 502 of the structure pointed to by a5.
- `clear_structure_fields_2`: Clears several 32-bit longwords at offsets 344, 348, 352, 332, 336, and 340 of the structure in a5, and clears a 16-bit word at offset 356 of the structure in a5 before returning.
- `call_library_vector_1414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 1414 of that base, returning its result to the caller.
- `copy_word_pair_within_structure`: Copies two 16-bit words from offsets 320 and 324 of a structure pointed to by a5 to offsets 496 and 498 of the same structure, then returns.
- `fetch_word_from_stack`: Loads a pointer from the stack into a register, reads a word from the location pointed to by that pointer into a data register, and increments the stack pointer by two.
- `load_address_to_a0_2`: Loads the address of the 32-bit word at offset 488 of the structure in a5 into a0.
- `initialize_linked_list_node`: Writes 8 to offsets 12 and 14 of a structure in a0, clears offsets 8, 10, and 18, stores d0 at offset 16, and then performs a circular linked list insertion using a pointer from a stack-allocated structure.
- `load_address_to_a0_3`: Loads the address at offset 392 of a structure pointed to by a5 into a0.
- `swap_list_pointers_2`: Uses a0 as a pointer to a structure, retrieves two pointers from offsets 0 and 4, and swaps them so that the first pointer points to the second and the second points to the first.
- `setup_and_link_nodes`: Initializes a structure at offset 10546 of a6 with specific values, then performs a circular linked list insertion involving another structure at offset 10566 of a6.
- `call_subroutines`: Calls two consecutive subroutines and then returns.
- `process_sorted_list`: Iterates through a linked list, comparing values at offset 8 of nodes against a threshold, and performs list manipulations and insertions if certain conditions are met.
- `iterate_and_modify_list`: Loads a pointer from an offset of 10562 of a structure into a0, enters a loop that checks a 16-bit word at offset 16 of the current node, calls another routine if the value is non-negative, and performs an OR operation on a 16-bit word at offset 18 of the node before moving to the next node in the list.
- `update_list_attributes`: Iterates through two different linked lists and performs bitwise OR operations on the value at offset 18 of nodes if their offset 10 value falls within a specific range.
- `format_two_status_strings`: Disables interrupts, calls a subroutine twice to format strings using two different four-byte constants and specific memory pointers, and then calls a library function using a pointer from a structure.
- `format_status_string_2`: Copies several values into a structure in a0, constructs a string starting with a specific four-byte constant and a space into a buffer at offset 40 of a0, clears multiple offsets within the structure, and calls a library function using a pointer from a5.
- `prepare_structure_pointers_for_clearing`: Loads an address from an offset of the structure in a6 into a0, calls clear_structure_fields_3, and then loads a different address from an offset of the structure in a6 into a0.
- `clear_structure_fields_3`: Sets the byte at offset 104 of a structure to zero, sets offsets 100 and 98 to 2 and 12 respectively, and clears offsets 110, 102, and 80.
- `process_status_string_buffer`: Clears a byte at offset 55 of a structure pointed to by a pointer at offset 276 of a5, calls three routines, and loops if bit 7 of d0 is set, a byte at offset 158 of a6 is non-zero, or a word at offset 170 of a6 is zero.
- `update_structure_fields_2`: Initializes several fields in a structure pointed to by a value at offset 276 of a5, then enters a loop that adds a word from a global variable to offset 68 of that structure and calls another routine if certain conditions are met, finally updating offset 80 of the structure with a value from offset 76 if it is larger.
- `update_structure_state`: Loads a pointer from offset 276 of a5, calls a subroutine, performs division on a word from the pointer, and enters a loop that modifies various offsets in the structure and calls other subroutines based on conditions in a6.
- `update_structure_pointer`: Loads a pointer from a structure in a5, checks a word at offset 56 of that pointer, and if it is zero, clears three words at offsets 70, 72, and 74 of the pointer, calls another routine, and finally stores a new pointer into the original structure offset.
- `decrement_and_branch_2`: Loads a pointer from an offset of a structure in a5 into a4, then decrements a word from a4 in d0 twice based on conditional checks before branching.
- `update_status_word`: Calls another routine and stores the resulting 16-bit word into offset 64 of a structure pointed to by a4.
- `decrement_timer_counter`: Checks a counter at offset 150 of a4; if zero, it conditionally sets bit 5 of d0 based on a byte at offset 12484 of a6 and updates a value at offset 96 of a4 by subtracting a value from offset 140 of a6.
- `calculate_complex_value_2`: Compares bytes at offsets 86 and 84 of two different structures, and if both are zero, calculates a value based on a signed byte from offset 98 of a6 and adds it to a value from offset 13858 of a6.
- `retrieve_structure_data`: Checks bytes at offsets 54 and 54 of two structures, potentially inverting a byte at offset 168 of a6, and returns two words from offset 70 of a structure.
- `compare_structure_values`: Loads two pointers from a6 into a0 and a1, checks bytes at offset 54 of both, and if both are non-zero, performs a series of arithmetic operations and comparisons using values from a5 and a6.
- `check_byte_and_copy`: Checks a byte at offset 54 of a structure in a1; if non-zero, it copies the contents of a1 to a0 and performs a comparison of a6 and a7 before returning.
- `modify_stack_value_and_return_constant`: Loads a word from an offset of 192 in the stack frame, adds 192 to it, and returns the constant 160.
- `format_string_with_spaces`: Calls three different routines using pointers derived from a structure at offset 276 of a5, and writes the bytes 32, 48, and 0 to a destination pointed to by a1.
- `format_string_data`: Calculates a value based on a 16-bit word at offset 68 of a structure in a4, then writes a sequence of bytes to a destination pointed to by a1 including a character, a digit, and a formatted string fragment.
- `clear_string_byte`: Loads a pointer from offset 276 of a5, calculates an offset for a1, calls another routine, and clears a byte at the address in a1.
- `format_status_string`: Checks bit 7 of a word at offset -66 of a structure in a6; if set, it loads a pointer from offset 276 of a5, sets a byte at offset 116 of that pointer to 32, and calls several routines to format strings using bytes 32, 48, and 0; otherwise, it checks bit 7 of a byte at offset 158 of a6 and calls a routine to format a string with byte 0 at offset 116 of a pointer derived from a5.
- `search_table_for_match_2`: Loads a sequence of words from a table via a pointer in a0, then checks if a word is zero or matches the word in d0; if a match is found, it returns after adding the value in d2 twice to a pointer.
- `branch_to_target`: Performs a relative branch to another location.
- `initialize_and_process`: Initializes various structure fields, manages callbacks, processes sequences of operations, and handles conditional execution loops until a zero flag condition is met.
- `update_entity_structure`: Initializes multiple memory locations with specific values, calls several routines to process data structures, updates entity positions and states, and manages callback execution based on conditions.
- `calculate_and_jump`: Prepares a memory address for data processing and performs an indirect jump through a pointer in register a3 to execute a function from a table.
- `frag_bsr_cmp_sub_addi_eori_or_rts`: Short code fragment that calls initialize_and_call_stack, then compares d0 with d3, then subtracts d0 from d4, then adds 37 to the memory just below a5 (moving a5 down), then exclusive-ors 37 into the memory just below a5 (moving a5 down), then subtracts d0 from d0, then merges d0 into d0, then returns.
- `frag_bsr_cmp_sub_move_or_rts`: Short code fragment that calls initialize_and_call_stack, then compares d0 with d1, then subtracts d0 from d4, then copies the memory just below a5 (moving a5 down) to d1, then copies the memory just below a5 (moving a5 down) to d2, then copies the memory just below a5 (moving a5 down) to d3, then copies the memory just below a5 (moving a5 down) to d2, then subtracts d0 from d0, then merges d0 into d0, then returns.
- `frag_bsr_cmp_sub_move_or_rts_2`: Short code fragment that calls initialize_and_call_stack, then compares d0 with d3, then subtracts d0 from d4, then copies the memory just below a5 (moving a5 down) to d4, then copies the memory just below a5 (moving a5 down) to d5, then copies the memory just below a5 (moving a5 down) to d6, then subtracts d0 from d0, then merges d0 into d0, then returns.
- `manage_entity_lifecycle`: Increments a word at offset 146 of a structure in a6, calls subroutines, and enters a loop that performs conditional updates to offsets in a5 and a6 before executing a function via a pointer at offset -146 of a6.
- `update_structure_values`: Calls another routine, then modifies a structure in a5 by storing a word at offset 320, a long at offset 332, and setting offsets 336, 344, and 348 to zero, while storing the value 2048 at offset 348.
- `initialize_structure_fields_2`: Calls another routine, sets a word at offset 534 of a structure in a5 to 65535, sets a byte at offset 367 to 33, sets bit 0 of a byte at offset 367, clears a word at offset 364, calls several other routines, and finally calls a routine using a pointer from a structure in a6.
- `modify_structure_state`: Calls another routine, sets bit 4 of a byte at offset 367 of a structure in a5, clears two bytes at offset 360, calls another routine, stores a value into offset 336 of a structure in a5, calls several other routines, performs arithmetic on a word at offset 367, and finally calls a routine using a pointer from a structure in a6.
- `decrement_and_branch_3`: Decrements a word value at offset 168 of the structure in a5, branches to an address if the result is less than or equal to zero, then decrements another word value at offset 144 of the same structure.
- `update_entity_parameters`: Calls another routine, sets a byte at offset 367 of a structure in a5, sets a word at offset 360, calls another routine, performs bitwise operations on a word at offset 364, calls another routine, and enters a loop that calculates values and updates offsets 356 and 366 of a structure in a5 based on comparisons.
- `calculate_entity_parameters`: Initializes several registers, calls subroutines, and if certain conditions are met, modifies offsets in a5 and calls subroutines to update values based on a comparison of d0 and a constant.
- `compare_word_with_structure_offset`: Compares the value one hundred sixty to a word stored at offset one hundred fifty-six of a structure pointed to by a6; if the value is less than or equal to the stored word, it returns, otherwise it returns.
- `branch_to_address_2`: Performs a long branch to a relative address.
- `jump_to_address`: Immediately branches to a fixed address without performing any operations or modifying registers.
- `update_obfuscated_long`: Multiplies a 32-bit long at offset 11172 of a structure in a6 by two, optionally performs an XOR with a constant, and stores the result back to the same location after swapping its high and low words.
- `load_and_branch`: Loads a pointer from a fixed location and branches to another address, effectively acting as a jump table entry point.
- `set_flag_and_execute`: Sets a global flag to true, configures specific memory locations with constant values, executes a sequence of operations, then clears the flag and continues processing.
- `frag_bsr_move_moveq_bra`: Short code fragment that calls clear_structure_fields_2, then calls perform_masked_arithmetic, then copies 1536 to d0, then loads 8 into d1, then jumps to another point in the code.
- `update_counters_and_call_loop`: Calls two subroutines, sets a 16-bit word at offset 276 of a structure in a5, and enters a loop that calls a subroutine 16 times while adding values from a structure in a5 to another structure in a0.
- `call_subroutine_with_data`: Moves a 16-bit word from offset 352 of a structure in a5 into d0 and calls a subroutine.
- `call_subroutine`: Calls a subroutine at a relative address.
- `call_initialization_routines`: Calls two different routines and then compares d0 with d4.
- `set_bits_and_call`: Sets bit 0 of a byte at offset 383 of a structure in a5, increments a word at offset 328 of a structure in a5, and calls two other routines.
- `configure_structure_fields`: Writes word-sized data to specific offsets in a structure, clears certain fields, sets flags, and performs arithmetic operations on structure members before continuing execution.
- `update_entity_state_and_lookup_table`: Sets specific bytes at offsets 366, 397, and 367 of a structure in a5, then enters a loop that checks a byte at offset 160 of a structure in a6.
- `process_indexed_data_list`: Calculates an index and offset using values from a structure in a5, then enters loops that use dbra to iterate through data, calling a subroutine to process elements from a table or a list.
- `update_entity_state_and_velocity_2`: Updates an entity's position and velocity based on a comparison of values in a structure in a6, then enters a loop that manages state flags, decrements a counter, and modifies several fields in a structure in a5 including velocity components and status bits.
- `dampen_velocity_and_check_state`: Reduces two 32-bit values at offsets 332 and 336 of a structure in a5 by one-eighth of their current value, then checks a bitmask in a6 to conditionally call another routine, update a word at offset 282 of the structure in a5, and either clear the previously modified values or perform further logic based on a byte at offset 160 of a6.
- `update_velocity_and_position`: Stores a word at offset 283 of a structure in a5, calls a subroutine, and if the zero flag is not set, performs several operations including loading a pointer from offset 276 of a5 and calling two subroutines.
- `update_entity_state_and_velocity`: Sets a 16-bit value at offset 450 of a structure, modifies bits in a 16-bit word at offset 504, and calls several routines to update velocity, bounds, and table-based data within the structure in a5.
- `reset_entity_velocity_and_flags`: Clears two 32-bit longwords at offsets 332 and 336 of a structure in a5, then loads a 16-bit word from the stack into offset 358 of that structure.
- `initialize_nested_loops`: Clears three 16-bit words at offsets 320, 322, and 326 of a structure in a5, calculates a value by adding a word from a global variable at offset 3542 of a6 to 192 and stores it at offset 324 of the structure, then executes two nested loops that call another routine and modify the value at offset 324 before clearing several 32-bit longwords and 16-bit words at various offsets in the structure.
- `update_entity_bounds_and_state`: Checks if the difference between two 16-bit values at offsets 2222 and 2214 of a structure in a6 is less than 240; if so, it updates bounds in a structure in a5 and sets a byte at offset 2204 of the a6 structure to 255.
- `process_entity_logic_2`: Performs a complex sequence of operations including setting bits in a structure in a5, calling multiple subroutines, updating velocity and position values, and conditionally clearing or setting longwords at offsets 332 and 336 of a structure in a5.
- `update_entity_velocity_and_position`: Decrements two 16-bit velocity values in an entity structure by a value stored in a local variable, then updates the entity's position by adding a set of coordinate offsets from a global structure through a loop.
- `process_offset_data`: Loads a pointer from offset 276 of a5 into a4, loads a word from offset 108 of a4 into d0, performs a bitwise OR between d0 and a word from offset 106 of a4, and branches to another instruction if the result is non-zero.
- `call_subroutines_and_return`: Loads an address into a0 and calls two subroutines before returning.
- `load_address_and_branch_5`: Loads an address into a0 and branches to another routine.
- `apply_scaled_offsets`: Loads two 32-bit longwords from offsets 332 and 336 of a structure in a5, doubles them, adds the results to the 32-bit longwords at offsets 320 and 324 of the same structure, calls another routine, and then subtracts the doubled values from the offsets 320 and 324.
- `reset_and_adjust_bcd`: Sets d0 to 16128, clears d1 through d5, calls another routine, stores a word at offset 534 of a structure in a5, calls another routine, clears a longword at offset 332 and a word at offset 364 of a structure in a5, sets bit 0 of a byte at offset 397, calls another routine, performs BCD adjustment, and branches.
- `update_structure_and_call_subroutines`: Sets a 16-bit word at offset 358 of a structure in a5, checks a byte at offset 160 of a structure in a6, and if that byte is zero, performs a series of checks on a structure in a4 and a5, updates three 16-bit words at offsets 320, 324, and 328 of a structure in a5 from a structure in a0, increments the word at offset 328 of the structure in a5, and calls two subroutines.
- `frag_and_move_cmp_sub_or_rts`: Short code fragment that masks d0 with d0, then copies d0 to d0, then compares d4 with d0, then copies d0 to d0, then masks d0 with d0, then subtracts d0 from d0, then merges d0 into d0, then returns.
- `call_subroutine_at_offset_24286`: Calls a subroutine located at a fixed offset from the program counter.
- `update_structure_values_4`: Calls another routine, writes 32 to offset 360 of a structure in a5, loads a pointer from offset 276 of a5 into a0, writes 200 to offset 108 of the structure in a0, tests a byte at offset 58 of the structure in a0, and if non-zero calls another routine.
- `sync_structure_data`: Sets a byte at offset 271 of a structure in a5, calls subroutines, and enters a loop that checks a word in a structure pointed to by a5 and performs bitwise operations and subroutine calls.
- `branch_with_data_load`: Loads 12 into d0, loads a word from offset 5794 of a structure in a6 into d1, loads a PC-relative address into a0, and branches to another routine.
- `compare_and_update_bounds`: Loads 524 into d0, loads a word from offset 3582 of a6 into d1, loads a pointer into a0, adds a word from offset 340 of a5 to 192 to get d2, and if d2 is greater than or equal to d1, calls two other routines before returning.
- `clamp_and_update_values_2`: Clamps a word at offset 320 of a5 between 4 and 380, compares a word at offset 324 of a5 with a word at offset 3558 of a6, updates offset 324 of a5 based on several comparisons and additions, and calls three subroutines if certain conditions are met.
- `clamp_and_update_values`: Clamps a 16-bit word at offset 320 of a structure in a5 between 4 and 316, then updates a 16-bit word at offset 324 of the same structure using a value from offset 3542 of a structure in a6.
- `fetch_table_entry`: Uses the lower nibble of d0 to index into a table of 16-bit words and returns the value found at that location.
- `initialize_object_state`: Calls a routine with a constant value of one hundred and a pointer to itself, then performs a large block of data transfers from a structure in a5 to a structure in a0.
- `execute_conditional_calls`: Tests a word at offset 206 of a structure in a6 and, if not negative, calls two subroutines using an address loaded into a0 from the program counter.
- `set_status_and_branch`: Sets the sign flag based on a byte at offset 284 of a structure in a5 and branches to another routine.
- `call_subroutines_and_modify_d1`: Calls two subroutines, decrements d1 by 8, and sets d2 to 0.
- `process_complex_state`: Stores a byte at offset 284 of a structure in a5, decrements a word at offset 206 of a structure in a6, performs several calls to modify offsets 320, 324, 356, 280, 282, 364, 367, and 276 of the structure in a5, and finally executes a loop that calls another routine and branches to an indirect address.
- `update_and_branch`: Writes 512 to offset 356 of a structure in a5, calls two routines, increments a word at offset 206 of a structure in a6, and branches to another location.
- `store_word_and_branch`: Stores a word from register d0 into offset 278 of a structure in a5 and branches to another routine.
- `update_structure_values_in_loop`: Enters a loop where it divides a word from offset 324 of a5 by two and stores it at offset 332 of a5, swaps the high and low words of a longword from offset 280 of a5 and stores it back, copies the new high word to offset 398 of a5, calls another routine, and if a byte at offset 169 of a6 is non-zero or a specific condition is met, it decrements a word at offset 278 of a5 and loops if the value is not zero.
- `configure_and_loop_structure`: Sets several registers, calls a library routine, sets bits in a byte at offset 367 of a structure in a5, stores words at offsets 534 and 538, calls several routines, sets words at offsets 276 and 280, and enters a loop that updates a word at offset 336 and performs conditional logic based on a word at offset 320.
- `update_counter_and_state`: Updates counter values in a structure based on conditional checks, modifies state flags, and adjusts related counters using modulo arithmetic and branch conditions.
- `fetch_and_branch`: Loads a word from offset 276 of a structure in a5, doubles it, uses the result to index into a table to load a word into d0, and branches to another location.
- `update_entity_state_2`: Updates entity state by modifying various properties based on conditional checks, including incrementing counters and handling different state transitions.
- `increment_and_check_condition`: Increments a counter value at a specific memory location after checking that another value matches expected conditions, then performs a jump to another routine.
- `clamp_and_branch`: Decrements a word value at offset 62 of the structure in a0, compares it with the constant 8, branches to an address if the result is greater than or equal to 8, otherwise sets the value at that offset to 8 and branches to the same address.
- `increment_and_branch`: Adds the constant 500 to a word value at offset 6c of the structure in a0, adds the constant 500 to a long value at offset 4c of the same structure, then branches to an address.
- `setup_and_branch_2`: Sets word values at specific memory locations, calls a routine with a relative offset, then branches to another address.
- `initialize_and_execute_3`: Sets multiple register values, writes specific constants to memory locations at fixed offsets, and calls several routines in sequence before executing a final jump to another routine.
- `decrement_and_check`: Decrements a word value at a specific memory location, checks if the result is zero, calls a routine with a relative offset, then branches to another address.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `check_and_execute_condition`: Checks a bit flag conditionally loads different addresses, tests a counter value, and executes a library call with specific parameters based on the conditions.
- `execute_and_branch_2`: Calls a routine with a relative offset, then branches to another address in the code flow.
- `update_entity_state_and_flags`: Updates a byte at offset 367 of a structure by performing a bitwise OR with 9, then executes a sequence of calls that modify a 16-bit word at offset 340 and a 16-bit word at offset 534.
- `execute_looping_function`: Pushes d0 to the stack, then enters a loop that calls a function via a pointer at an offset from a6, using a value from a structure in a5 and a comparison with a value at an offset from a6 to determine the loop count and exit condition.
- `save_and_restore_counter`: Saves a 16-bit value from a global variable to the stack, clears that variable, calls another routine, then restores the original value back to the global variable.
- `push_and_branch`: Pushes a word value from register d0 onto the stack and then branches to another address.
- `compare_and_continue`: Continues processing while comparing values and updating state based on comparison results, eventually jumping to another routine when conditions are met.
- `process_entity_logic`: Clears a longword at offset 328 of a structure in a5, performs several conditional branches based on a word at offset 276 of a5, and executes a sequence of subroutines that manipulate various offsets in a5 and a6.
- `update_entity_collision_and_state`: Updates an entity's state by checking its bounding box against another structure, adjusting its coordinate values, and performing a series of conditional updates and arithmetic loops based on the resulting distance and state flags.
- `call_subroutine_via_pointer`: Calls a subroutine using a word-sized address stored at an offset from a pointer in a3.
- `calculate_and_loop_offset`: Calculates a value based on the difference between a word at offset 358 of a5 and a value in d0, updates words at offsets 278 and 280 of a5, calls two subroutines, and enters a loop that decrements a word at offset 280 of a5 until it reaches zero.
- `setup_and_manage_entity`: Initializes entity properties including callback structures, stores routine pointers, sets up movement values, and manages conditional execution based on state checks.
- `initialize_and_update_entity`: Sets up initial values for entity properties including flags and counters, decrements a counter, and manages conditional updates based on comparison results.
- `execute_and_branch`: Calls another routine, stores the constant 50 at offset 114 of the structure in a5, calls another routine, checks if the result is zero and branches to an address if not, otherwise branches to yet another address.
- `calculate_and_store_offset`: Calculates an offset value using arithmetic operations on data from a structure, fetches data from that calculated address, and stores the result in multiple memory locations.
- `calculate_offset_value`: Calculates a value by adding 16 to a word at offset 358 of a structure in a5, masking it, shifting it left by 4, and adding it to d0 before branching.
- `calculate_offset_value_alt`: Calculates a value by adding 8 to a word at offset 358 of a structure in a5, masking it, shifting it left by 5, and adding it to d0 before branching.
- `accumulate_structure_fields`: Runs a loop that calls another routine and then adds the resulting values in d0, d1, and d3 to words at offsets 320, 324, and 276 of a structure in a5.
- `manage_callback_and_structure`: Stores d5 and d4 into offsets 370 and 362 of a5, calls several subroutines, increments a longword at offset 12494 of a6 if a condition is met, sets a pointer at offset 534 of a5, and updates a word at offset 156 of a6.
- `subtract_and_call`: Subtracts a word from a structure in a5 from a word in a6, then calls two subroutines and returns.
- `execute_sequence_of_calls_4`: Calls another routine, branches to another routine, loads a word from offset 352 of a structure in a5 into d0, calls another routine, and sets bit 1 of a byte at offset 367 of the structure in a5 before returning.
- `set_specific_bit`: Sets bit 1 of a byte value located at a specific offset in a structure using a bitwise OR operation with a constant mask.
- `decrement_and_loop`: Decrements a word at offset 360 of a structure in a5, then branches to another routine if the result is less than or equal to zero, otherwise it branches to another routine.
- `update_structure_and_execute_callback`: Increments a value in a global variable and conditionally adds a word from a structure to a longword in another global variable based on bits 6 and 7 of a word at offset 506 of the structure in a5.
- `set_and_branch`: Sets a byte value to 255 at a specific offset in a structure and then branches to another routine to continue execution.
- `process_entity_movement`: Manages entity movement by processing list nodes, storing routine pointers, updating positions, and handling directional changes through conditional logic.
- `jump_to_execute_sequence_of_calls_4`: Jump stub: passes control straight on to execute_sequence_of_calls_4.
- `process_entity_and_callback`: Initializes callback structures, sets flags, stores routine pointers, updates entity list nodes, and manages conditional execution based on zero flag states before continuing to execute sequences.
- `copy_jump_table_data`: Performs a loop that copies a series of longwords from a global variable to a destination pointed to by a register, then calls a subroutine using an address from that destination.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `disable_interrupts_and_trap`: Branches to an offset, writes 7fff to the DMA and interrupt enable registers, loads a pointer into a0, stores it at an offset, and executes a trap.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `search_and_copy_table`: Disables interrupts, calls another routine twice with different d0 values to search a table, and if successful, copies a block of data from a table to a destination and jumps to a pointer from that table.
- `search_sequential_memory_tables`: Loads four different memory addresses into a1 and calls another routine for each, returning if any call sets the zero flag, otherwise it calls a reset routine and executes a function via a pointer.
- `allocate_memory`: Calls a function via a pointer in a library base to allocate 11264 bytes of memory.
- `setup_and_io`: Moves a pointer from a6 to a1, sets up values in the structure at a1 using d0 and d1, performs a multiplication operation with d0, calls a library function to execute an I/O operation, and returns.
- `analyze_memory_regions`: Analyzes memory regions by checking type information, calculating offsets, and accumulating statistics about memory usage patterns.
- `process_and_update`: Initializes several values in a structure, decrements a counter at offset 28 of the structure in a6, checks if the result is zero and branches to an address if so, otherwise performs calculations with pointers and compares addresses.
- `search_table_for_match`: Iterates through a table of 16-bit words, comparing each to a value in d0, and returns either a 32-bit long from an offset of the matching entry or a value derived from d0 if a negative word is encountered.
- `jump_through_pointer`: Loads a pointer from a fixed offset in a6, resets the system, then jumps to that pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_with_unconditional_branch`: Returns immediately or performs an unconditional short branch to a fixed offset.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_29`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_30`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `disable_interrupts`: Writes a specific value to an interrupt control register and returns immediately.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_long_constant`: Stores the constant value an address into a global variable and then returns.

### Disk.1 bytes 0-5120 (code never loaded by a reference run)

- `setup_and_execute_2`: Sets up the stack pointer and system registers, calls initialization routines, copies data between memory locations using a loop with a decrementing counter, then executes a jump table function.
- `probe_chip_memory_regions`: Loads four chip memory base addresses (at offsets a fixed address, a fixed address, a fixed address, and a fixed address) into a1 in sequence, calling a test subroutine after each load.
- `frag_move_moveq_movea_jsr_tst_rts`: Short code fragment that copies 11264 to d0, then loads 2 into d1, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `submit_disk_io_request`: Copies a pointer from a4 into a1, stores a0 and a value computed by multiplying d0 by 512 into fields at offsets 40 and 36 of that structure, sign-extends d1 into offset 44, sets the command field at offset 28 to 2, then calls the operating system DoIO entry point.
- `check_and_return`: Reads a word value from a table, compares it with a register value, and returns a specific long value based on the comparison result.
- `save_and_update_bounds`: Saves register contents to a local storage area, calculates a difference between two word values, stores the result, and updates maximum and minimum bounds based on comparisons.
- `frag_movem_bsr_rte`: Short code fragment that copies several registers to or from memory, then calls another routine, then copies several registers to or from memory, then returns from the exception.
- `handle_input_and_update`: Processes input data from hardware registers, updates internal state variables, and configures interrupt settings.
- `compare_character_sequences`: Compares character sequences from two memory locations, processes each character through another routine, and counts matching characters until a mismatch or end of sequence is found.
- `configure_disk_dma`: Sets up DMA parameters for disk operations, waits for completion with timeout, and manages retry logic based on status flags.
- `process_data_and_accumulate`: Processes data from memory locations by applying bitwise AND operations with a constant, performs arithmetic operations on the results, stores the processed data to another memory location, accumulates the processed values, and returns the final accumulated value.
- `update_input_state`: Updates input state variables based on arithmetic operations, modifies hardware port bits depending on conditions, and calls other routines to process input.
- `frag_move_bsr_tst_bne_rts`: Short code fragment that copies d0 to the memory at an offset from a6, then calls another routine, then tests the memory at an offset from a6, then branches if the last result was not zero, then calls another routine, then returns.
- `set_fire_button`: Sets bit 0 of a global variable, then configures hardware registers to enable fire button detection, and finally clears a bit in the hardware register before returning.
- `frag_move_bsr_btst_bne_moveq_beq_rts`: Short code fragment that copies 4 to the memory at an offset from a6, then calls another routine, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then loads 50 into d0, then calls another routine (2 times in a row), then tests bit 2 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bclr_moveq_bsr_bset_bra`: Short code fragment that clears bit 1 of a fixed memory address, then loads 1 into d0, then calls another routine, then sets bit 1 of a fixed memory address, then loads 1 into d0, then jumps to another point in the code.
- `frag_movem_bsr_rts`: Short code fragment that copies several registers to or from memory, then calls another routine, then copies several registers to or from memory, then returns.
- `read_joystick_data`: Reads joystick data from hardware registers, applies bitwise operations to the data, uses the processed data as an index to access a lookup table, and stores the results in memory locations with additional bit manipulation.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (subi.b) and then falls through into the code that follows, with no return of its own.
- `handle_input_and_update_bits`: Handles input from hardware registers by clearing and setting bits, processes input data through bitwise operations, stores processed data to memory, updates bit flags in a memory array based on the processed data, and returns after completing the operations.
- `process_linked_list_entries`: Iterates through a linked list structure using a loop that continues while the current entry is positive, calling another routine for each entry and storing the result in a global variable.
- `increment_and_process_counter`: Increments a counter value in a global variable and processes it through another routine, continuing to increment until the counter reaches zero.
- `validate_linked_list_structure`: Validates a linked list structure by traversing nodes, checking for specific conditions at each node, and returning based on whether the traversal completes successfully.
- `initialize_linked_list_node_2`: Initializes fields of a linked list node structure by copying data from stack offsets, setting up pointers between nodes, and calling routines to process the initialized node.
- `calculate_and_store_values`: Calculates values from linked list data, performs arithmetic operations on memory addresses, and stores results in global variables before returning a combined value.
- `search_linked_list`: Searches through a linked list structure by traversing pointers, compares a value with a field in each node, and returns when it finds a matching value or reaches the starting node.
- `search_linked_list_by_offset`: Searches through a linked list structure by traversing pointers, compares a value with a field at a specific offset in each node, and returns when it finds a matching value or reaches the starting node.
- `frag_divu_move_swap_bsr_moveq_add_sub_r`: Short code fragment that divides d0 by 6236 (unsigned), then copies d0 to the memory at an offset from a6, then swaps the halves of d0, then copies d0 to the memory at an offset from a6, then calls another routine, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then adds d0 to the memory at an offset from a6, then subtracts d0 from the memory at an offset from a6, then returns.
- `update_timer_parameters`: Copies a pointer from local storage to another location, updates a word value at offset -1048, and calls another routine when the values differ.
- `copy_data_block`: Copies bytes from one memory location to another while managing two different data sources through pointer and counter variables, updating the source pointer and decrementing a word counter.
- `process_disk_operation`: Initializes a flag, copies input data to local storage, performs several conditional operations including DMA setup and status checks, and updates values in a lookup table based on comparisons.
- `clear_global_data`: Clears a large block of global variables starting at an offset of -1112 from the stack frame pointer, writing zero values to 256 32-bit words and several 16-bit words, then returns.
- `update_counters_and_process`: Updates counter values in a data structure based on comparisons between two longword values, then calls other routines to handle buffer operations and updates the counter values accordingly.
- `circular_buffer_write`: Writes bytes to a circular buffer using a pointer and counter, updates the buffer position with modulo arithmetic, and returns after processing all input bytes.
- `rotate_buffer_copy`: Copies bytes from a circular buffer at an offset determined by parameters, updating the read and write positions in the buffer.
- `frag_movem_moveq_dbra_bsr_add_addx_rts`: Short code fragment that copies several registers to or from memory, then loads 0 into d0, then loads 9 into d7, then loops back while counting down d5, then calls another routine, then adds d6 to d6, then adds d0 and the extend flag to d0, then loops back while counting down d7, then copies several registers to or from memory, then returns.
- `frag_bsr_addq_cmpi_ble_moveq_rts`: Short code fragment that calls another routine, then adds 2 to d0, then compares d0 with 63, then branches if the comparison was less or equal, then loads 0 into d0, then returns.
- `decrement_counter_2`: Decrements a word counter at offset -1080 from the stack frame pointer, calls another routine when the counter reaches zero, and updates related pointers in memory.
- `process_counter_loop`: Processes a counter loop that decrements a word counter at offset -1080 from the stack frame pointer, calling another routine when the counter reaches zero, and updates a relative value based on conditional logic.
- `lookup_table_access`: Accesses a lookup table using a byte value as index, then performs conditional operations based on the result.
- `frag_move_lea_bsr_beq_addq_rts`: Short code fragment that copies d0 to the stack, then loads the address of the memory at an offset from a6 into a0, then calls another routine, then branches if the last result was zero, then adds 4 to a7, then returns, then copies the top of the stack to d0.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `allocate_memory_chunk`: Aligns a memory block size to 8-byte boundaries, performs linked list traversal to find an appropriate slot, and calls another routine to manage the allocation when conditions are met.
- `manage_memory_block`: Aligns a memory block size to 8-byte boundaries, determines an allocation area based on address comparison, and manages linked list connections by updating pointers and calling other routines.
- `update_linked_list_node`: Updates a linked list node by copying data from the next node and accumulating its value into the current node's value field.
- `accumulate_and_find_max`: Traverses a linked list structure, accumulating values and tracking the maximum value encountered during traversal.
- `calculate_and_allocate_block`: Computes address offsets based on input parameters, determines a memory block size, and manages linked list connections by calling routines to update pointers when conditions are satisfied.
- `initialize_struct_fields`: Clears specific fields in two memory structures located at fixed offsets from the stack pointer.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a5, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a6 into a5, then calls another routine, then returns, then loads the address of the memory at an offset from a6 into a5, then calls another routine, then returns.
- `handle_interrupt_context`: Saves the current stack pointer and frame pointer in a structure, restores frame and stack pointers from another location, and calls another routine while managing register contents.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_ext_add_move_bsr_sub_bmi_addq_rts`: Short code fragment that sign-extends d0, then adds the memory at an offset from a6 to d0, then copies d0 to the stack, then calls another routine, then copies the memory at an offset from a6 to d0, then subtracts the top of the stack from d0, then branches if the last result was negative, then adds 4 to a7, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then calls another routine, then loads the address of the memory at an offset from a6 into a0, then calls another routine, then loads the address of the memory at an offset from a6 into a0.
- `frag_move_clr_lea_rts`: Short code fragment that copies a0 to the memory at a0, then copies a0 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at an offset from a0, then returns.
- `initialize_structure`: Initializes a data structure by setting up pointers and registers, then calls another routine to process the initialized data before returning.
- `insert_and_update_node`: Inserts a node into a linked list structure, updates its properties, and increments a counter in the process.
- `convert_lowercase`: Converts lowercase ASCII characters to uppercase by adding a constant value to the input byte when it falls within the lowercase range, otherwise returning immediately.

### Disk.1 bytes 6144-7936 (code never loaded by a reference run)

- `process_memory_data`: Processes memory values through several operations including shifts, masks, and arithmetic calculations, then calls multiple routines to handle different aspects of the processed data.
- `frag_moveq_bsr_bra`: Short code fragment that loads 10 into d0, then calls another routine, then loads 10 into d0, then jumps to another point in the code.
- `frag_move_beq_bsr_movea_bra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then jumps to another point in the code, then returns.
- `update_pattern_counter`: Increments a word value at offset -1060 from a6 and checks if it's less than 80, returning early if so.
- `copy_pattern_data`: Copies 8 bytes from a lookup table to a destination buffer, advancing both pointers with fixed offsets.
- `frag_swap_bsr_ror`: Short code fragment that swaps the halves of d0, then calls another routine, then swaps the halves of d0, then rotates d0 right by 8, then calls another routine, then rotates d0 right by 8.
- `frag_ror_bsr`: Short code fragment that rotates d0 right by 4, then calls another routine, then rotates d0 right by 4.
- `frag_move_andi_bsr_rts`: Short code fragment that copies d0 to the stack, then masks d0 with 15, then copies a location in the code to d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `set_delay_values`: Loads several delay values into registers and repeatedly calls another routine with these values, performing a loop that increments a counter at offset -74 before returning.
- `adjust_velocity_value`: Performs arithmetic operations on register values, handles conditional branches based on comparisons, and calls another routine with updated parameters while managing stack contents.

### Disk.1 bytes 10240-10496 (code never loaded by a reference run)

- `execute_unspecified_sequence`: Performs a logical OR on d0, calls two routines using offsets from a6, restores a0 and d0 from the stack, and returns.
- `frag_add_bsr_bne`: Short code fragment that adds d0 to d0 (2 times in a row), then calls save_context_and_return, then branches if the last result was not zero.
- `update_structure_limit`: Compares two 16-bit words from a structure pointed to by a value in a6, and if the second word is smaller than the first, it updates the structure with the smaller value and modifies its contents using d0 and other registers before returning.
- `frag_add_bsr_bne_2`: Short code fragment that adds d0 to d0 (2 times in a row), then calls update_structure_limit, then branches if the last result was not zero.
- `save_context_and_return`: Saves registers d1 and d2 to a structure at offset 268 from a pointer found at offset 10786 of a6, writes a signed word from offset 6 of that structure to the hardware register at a fixed address, stores a0 at offset 8 of the structure, and returns using an exception return.
- `frag_lea_cmpi_blt_rts`: Short code fragment that loads the address of a location in the code into a3, then compares d0 with 160, then branches if the comparison was less, then loads the address of a location in the code into a3, then returns.
- `frag_move_bsr`: Short code fragment that copies 1024 to d1, then calls another routine, then copies 1032 to d1, then calls another routine, then copies 1152 to d1, then calls another routine, then copies 1160 to d1.
- `frag_moveq_lea_bra_and_addi_jmp`: Short code fragment that loads 100 into d0, then loads the address of a location in the code into a0, then jumps to another point in the code, then loads 31 into d1, then masks d1 with d0, then adds 592 to d1, then loads 50 into d0, then loads the address of a location in the code into a0, then jumps to the address in a3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_moveq_move_add_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then loads 0 into d0, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_15`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_cmpi_rts`: Short code fragment that loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then compares d0 with 255, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_sub_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to d0, then subtracts the memory at a0 from d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_16`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_not_or_rts`: Short code fragment that loads 255 into d0, then inverts d0, then merges d1 into d0, then merges d2 into d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts`: Short code fragment that loads 255 into d0, then masks d0 with d4, then inverts d0, then merges d1 into d0, then merges d2 into d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_2`: Short code fragment that loads 255 into d0, then masks d0 with d3, then inverts d0, then merges d1 into d0, then merges d2 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_3`: Short code fragment that loads 255 into d0, then masks d0 with d3, then masks d0 with d4, then inverts d0, then merges d1 into d0, then merges d2 into d0, then returns.
- `frag_moveq_and_not_or_rts_4`: Short code fragment that loads 255 into d0, then masks d0 with d2, then inverts d0, then merges d1 into d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_5`: Short code fragment that loads 255 into d0, then masks d0 with d2, then masks d0 with d4, then inverts d0, then merges d1 into d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_6`: Short code fragment that loads 255 into d0, then masks d0 with d2, then masks d0 with d3, then inverts d0, then merges d1 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_7`: Short code fragment that loads 255 into d0, then masks d0 with d2, then masks d0 with d3, then masks d0 with d4, then inverts d0, then merges d1 into d0, then returns.
- `frag_moveq_and_not_or_rts_8`: Short code fragment that loads 255 into d0, then masks d0 with d1, then inverts d0, then merges d2 into d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_9`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d4, then inverts d0, then merges d2 into d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_10`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d3, then inverts d0, then merges d2 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_11`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d3, then masks d0 with d4, then inverts d0, then merges d2 into d0, then returns.
- `frag_moveq_and_not_or_rts_12`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then inverts d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_13`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then masks d0 with d4, then inverts d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_14`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then masks d0 with d3, then inverts d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_rts`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then masks d0 with d3, then masks d0 with d4, then inverts d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_asl_lea_adda_rts`: Short code fragment that masks d0 with 511, then shifts d0 left by 3, then loads the address of the memory at an offset from a6 into a0, then adds d0 to a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_17`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_not_or_rts_2`: Short code fragment that loads 255 into d0, then inverts d0, then merges d1 into d0, then merges d2 into d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_15`: Short code fragment that loads 255 into d0, then masks d0 with d4, then inverts d0, then merges d1 into d0, then merges d2 into d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_16`: Short code fragment that loads 255 into d0, then masks d0 with d3, then inverts d0, then merges d1 into d0, then merges d2 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_17`: Short code fragment that loads 255 into d0, then masks d0 with d3, then masks d0 with d4, then inverts d0, then merges d1 into d0, then merges d2 into d0, then returns.
- `frag_moveq_and_not_or_rts_18`: Short code fragment that loads 255 into d0, then masks d0 with d2, then inverts d0, then merges d1 into d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_19`: Short code fragment that loads 255 into d0, then masks d0 with d2, then masks d0 with d4, then inverts d0, then merges d1 into d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_20`: Short code fragment that loads 255 into d0, then masks d0 with d2, then masks d0 with d3, then inverts d0, then merges d1 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_21`: Short code fragment that loads 255 into d0, then masks d0 with d2, then masks d0 with d3, then masks d0 with d4, then inverts d0, then merges d1 into d0, then returns.
- `frag_moveq_and_not_or_rts_22`: Short code fragment that loads 255 into d0, then masks d0 with d1, then inverts d0, then merges d2 into d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_23`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d4, then inverts d0, then merges d2 into d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_24`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d3, then inverts d0, then merges d2 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_25`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d3, then masks d0 with d4, then inverts d0, then merges d2 into d0, then returns.
- `frag_moveq_and_not_or_rts_26`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then inverts d0, then merges d3 into d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_or_rts_27`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then masks d0 with d4, then inverts d0, then merges d3 into d0, then returns.
- `frag_moveq_and_not_or_rts_28`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then masks d0 with d3, then inverts d0, then merges d4 into d0, then returns.
- `frag_moveq_and_not_rts_2`: Short code fragment that loads 255 into d0, then masks d0 with d1, then masks d0 with d2, then masks d0 with d3, then masks d0 with d4, then inverts d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_andi_asl_lea_adda_rts_2`: Short code fragment that masks d0 with 511, then shifts d0 left by 3, then loads the address of the memory at an offset from a6 into a0, then adds d0 to a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_bset_bclr_rts`: Short code fragment that loads 116 into d2, then sets bit d0 of the top of the stack, then clears bit d0 of d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_and_store_data`: Compares a pointer value with another pointer and branches if they are not equal, performs arithmetic operations on data from memory locations, stores multiple register values into a structure at offset 29 of the stack frame, increments a long value in memory, and updates word values in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_move_subq_rte`: Short code fragment that merges 191 into the memory at an offset from a6, then copies 53898 to the memory at an offset from a3, then subtracts 5 from d0, then returns from the exception.
