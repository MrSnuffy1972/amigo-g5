# Game 671 (SuperTwintris v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00671). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (639963 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 41 raw-word lines |
| Functions named and described | pass, 211 of 211 named (0 author symbols), 211 of 211 described (57 by rule, 128 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2267 of 2267 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 268288 bytes, 48 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6679 of 6683 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5778 |
| code | 33674 |
| data | 600439 |
| padding | 72 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 462 | 45 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 152 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2941 | 70 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 67 | 36 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Super-Twintris (raw code file, load address unknown) | 1 | 3046 | 48 |

## Cases handled

- SuperTwintris_v1.0/SuperTwintris_v1.0.hdf: hard-disk image (AmigaDOS OFS, 672 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree SuperTwintris_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 115 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1832 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- SuperTwintris_v1.0/SuperTwintris_v1.0_hdf/SuperTwintris/data/Super-Twintris: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 21 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 19 immediate, 1 immediate+address, 1 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `dispatch_cop2_routines`: The routine stores a pointer in a global variable and executes indirect calls through offsets in a structure passed in register A0.
- `dispatch_indirect_jump`: The routine performs an indirect jump through a pointer to a jump table, transferring control to an address determined at runtime.
- `dispatch_indirect_jump_2`: Performs an indirect jump to a target address retrieved from a jump table.
- `mask_global_value`: The routine reads a global variable, applies a bitwise mask to clear specific bits, and returns the resulting value.
- `read_interrupt_request`: The routine reads the INTREQR hardware register and returns the value, likely checking for pending interrupt requests.
- `store_interrupt_request`: The routine writes a value from the stack into the INTREQ hardware register, likely acknowledging or clearing an interrupt request.
- `return_zero_value`: The routine returns a zero value immediately without performing any other operations or modifying data.
- `set_flag_in_struct`: The routine receives a pointer in register A1 and sets bit 1 in the byte at offset 14 of the pointed-to structure.
- `empty_stub_routine_2`: The routine is empty and returns immediately without performing any operations or modifying data.
- `patch_self_modifying_code`: The routine checks a global status variable and, if a specific condition is met, overwrites numerous memory locations with jump instructions pointing to new targets.
- `store_register_to_global`: The routine copies the value from a CPU register into a global variable associated with CIAB_PRA and then returns without further processing.
- `setup_cop2_dispatch`: The routine stores a global variable value, likely related to COP2LCH, and then performs an indirect jump through a jump table.
- `copy_byte_via_pointers`: The routine copies a single byte from a source address calculated via one pointer to a destination address calculated via another pointer.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `check_global_condition`: The routine checks if a global variable equals one of two specific values; if not, it returns 1, otherwise it returns 4.
- `initialize_pointer_table_entries`: The routine writes a sentinel value into a global variable and then stores the address of the next entry in that variable into three pointer fields located in two different structures, and also clears a word field in one of those structures.
- `copy_pointer_values`: Checks two pointers derived from an input address; if non-null, it dereferences them to copy 32-bit values into specific offsets of a global structure.
- `negate_nonzero_flag`: Returns zero if the input value in D0 is non-zero, and returns negative one if the input value is zero.
- `rotate_and_compare_byte`: Performs a bitwise rotation on a byte and compares the result against a global variable.
- `enter_infinite_loop_2`: Executes an infinite loop by repeatedly checking if a global variable is equal to itself.
- `calculate_scaled_offset`: Computes a value using division and multiplication on elements of a global array, then stores the result into a specific offset of a global structure.
- `check_bit_and_store_char_2`: The routine reads a byte from a global structure and checks a flag bit; if clear, it performs bit-testing logic to either store a constant or calculate a character value, potentially invoking a function pointer.
- `process_character_bit_logic`: The routine tests a specific bit in a global variable; if the bit is clear, it stores a constant byte at a memory offset, otherwise it calculates a character value based on a table index.
- `check_bit_and_store_char`: Tests a specific bit in a global variable; if clear, stores a constant byte at an offset in memory, otherwise calculates a character value from a table and calls a function pointer.
- `process_disk_data_byte`: The routine calculates a character value based on an index into a global table, calls another routine via a pointer, and returns a byte from an offset in a passed pointer.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `empty_stub_2`: The routine is empty and immediately returns without performing any operations.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_bra`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_2`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of the memory at an offset from a5 into a6, then calls return_immediately, then jumps to the address in a6.
- `return_immediately`: The routine contains no instructions other than the return statement.
- `patch_code_with_self_modifying_jumps`: The routine checks a global status and, if a specific condition is met, overwrites numerous memory locations with jump instructions pointing back to itself.
- `check_flag_and_dispatch`: Compares a register value against a global variable; if they match, it executes an indirect function call from a global table.
- `set_global_constants`: Sets three consecutive global variables to the values 102, 20, and 1 respectively.
- `wait_and_set_flags`: Sets two global variables to 102 and 22, sets a third to 1, then waits in a loop until a specific bit in a hardware register is cleared.
- `wait_for_bit_clear`: Waits in a loop until a specific bit in a hardware register is cleared.
- `wait_for_flag_and_loop`: Polls a global status byte until a specific bit is cleared, checks another bit, and then executes a decrementing loop on a register value.
- `enter_infinite_loop`: The routine consists of an unconditional infinite loop that prevents execution from returning to the caller.
- `loop_forever`: The routine enters an infinite loop without performing any operations or returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_register_value`: The routine immediately returns the value currently held in the D0 register.
- `validate_and_modify_register`: Validates a word register value against a memory range and triggers an exception if invalid, then clears a bit in a memory location based on the register value and modifies several other memory locations with bitwise operations.
- `return_d0_value`: Returns the value currently held in the D0 register to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_exec_and_memory_2`: The routine calls a function pointer from a global structure, writes specific constant values to global variables, and modifies memory locations.
- `initialize_exec_and_memory`: The routine calls a function pointer from a global structure, writes specific constant values to global variables, and modifies memory locations via pointers.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `process_input_and_timers`: Reads from the CIAA parallel port A register to handle keyboard or joystick input.
- `read_keyboard_serial`: The routine accesses the CIAA serial data register, indicating it handles input from the keyboard serial port.
- `fill_memory_buffer_loop`: Iterates through a memory range, writing specific constant values and results from other routine calls into consecutive memory locations.
- `calculate_offset_value`: The routine adds a constant to the input in D0, performs bitwise operations, and conditionally modifies the result based on a comparison with the A0 register.
- `decrement_table_entries`: The routine iterates through a table in memory, decrementing specific fields at fixed offsets within each entry until a limit is reached.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_copy_tables`: Sets hardware interrupt enable bits and video synchronization parameters, updates several global variables with constant values, and performs two loops to copy data from source tables into destination tables.
- `initialize_game_data_structures`: Clears several memory areas using nested loops, including a block of 13 words, a large 2D array of bytes, and a specific sequence of bytes at a fixed offset.
- `update_graphics_and_blitter_state`: Performs multiple blitter operations to clear or set bitmasks in memory tables using loops, then updates various global state variables and hardware registers including the blitter and copper.
- `update_display_bitmasks`: Updates bitmasks in a memory table using a loop based on a global value, modifies several global variables, and performs arithmetic on a data structure.
- `scale_and_store_index`: Checks if a word in a register is between 2000 and 2127 inclusive; if so, it subtracts 2000, multiplies the result by two, and stores it in a global variable before branching to another routine; otherwise, it branches to another routine.
- `update_graphics_and_state_tables`: Updates bitmasks in a table using a loop based on a global value, modifies several global variables, and performs arithmetic on a data structure.
- `update_table_entry`: Checks if a global variable is non-zero, calculates an offset into a table using a value from a global variable, and if a comparison passes, copies several words from the table to a destination structure and updates a bit in a global variable.
- `format_score_string`: Converts a numeric value from a memory location into an ASCII string by repeatedly dividing by ten and storing the resulting digits into a buffer.
- `clear_counter_and_store_char`: Clears a 32-bit global variable, stores the constant 48 in another global variable and then adds the ASCII code for '0' to it.
- `update_system_state`: Updates several global variables by adding or subtracting values based on comparisons, calls two routines, and writes values to hardware registers and a global variable before returning.
- `tiny_addi`: Small routine of 1 instruction that adds 16 to d5.
- `tiny_ori`: Small routine of 1 instruction that merges 69 into d0.
- `set_d0_bits`: Sets bit 6 and bit 2 of d0 using a bitwise OR operation.
- `tiny_ori_2`: Small routine of 1 instruction that merges 0 into (a0).
- `tiny_addi_2`: Small routine of 1 instruction that adds 0 to d5.
- `increment_data_register_d5`: Adds sixteen to the value stored in data register five.
- `set_data_0_register`: Performs a bitwise OR operation on the low byte of register d0 with the constant sixty-nine.
- `configure_blt_and_draw`: Calculates several values based on global variables, configures Blitter registers, and calls another routine within a loop that runs 5 times.
- `configure_blt_and_jump`: Calculates values from global variables, configures Blitter registers, and jumps to another routine.
- `branch_on_loop_counter`: Decrements a loop counter in d7 and branches to an earlier instruction if it is not zero, otherwise it branches to another routine.
- `swap_and_update_globals`: Clears a 16-bit value in a global variable, performs a series of 16-bit word moves between several global memory locations, and branches to another routine.
- `fade_palette_by_scanline`: Waits for a specific vertical beam position on each of 16 scanlines, then for each of 32 palette entries it scales the red, green and blue nibbles of a 16-bit value from a global table by a decreasing multiplier and writes the result to the color registers.
- `loop_then_reset_global_state`: Repeats a call to another routine while the low three bits of its returned word equal 7, then clears several global variables and writes 325 and 1605 to global variables.
- `update_sprite_attribute_buffer`: Calculates an offset into a table based on a value divided by 512, then writes a series of constant bytes to specific offsets within a memory block.
- `tiny_ori_3`: Small routine of 1 instruction that merges 255 into d0.
- `render_sprite_batch_2`: Sets up the blitter to draw multiple blocks of data, then enters a loop that decrements a counter, performs bitwise checks on a data structure, and writes specific byte patterns to memory based on those checks.
- `execute_blt_loop`: Decrements a global 16-bit value, calculates Blitter parameters using a multiplier, and calls another routine within a loop controlled by d1.
- `rotate_and_xor_table_word`: Advances a 16-bit index global, wrapping it to zero after reaching 31, then XORs the word from a table entry at that index with a global variable and rotates the low byte by an amount taken from the low six bits of the global, storing the result back to the global.
- `tiny_ori_4`: Small routine of 1 instruction that merges 0 into d0.
- `clear_data_register_zero`: Performs a logical OR operation on data register zero with zero.
- `configure_blitter_loop`: Sets several hardware registers for the blitter, then enters a loop that runs four times, calling another routine and incrementing a value from a global variable by 2800 each iteration.
- `perform_logical_or`: Performs a logical OR operation on register d0 with zero.
- `modify_registers`: Performs a logical OR operation on register d0 with zero, a logical OR operation on register d0 with six, and a bitwise rotate right on register d2.
- `performs_logical_or_operation`: Performs a logical OR operation on data register zero using zero as the operand.
- `clear_data_register_zero_2`: Sets the least significant byte of data register zero to zero.
- `tiny_ori_5`: Small routine of 1 instruction that merges 0 into d6.
- `clear_data_register_d0`: Performs a logical OR operation on data register d0 with zero.
- `perform_logical_or_on_d0`: Performs a bitwise logical OR operation on the lowest byte of the d0 register using a zero constant.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ror.b) and then falls through into the code that follows, with no return of its own.
- `tiny_ori_7`: Small routine of 1 instruction that merges 64 into d4.
- `copy_state_blocks_forward`: Performs a long sequence of word and long moves that copy values between many global variables and structure fields, shifting one state block into another and updating a pointer global to the address of a global variable.
- `copy_state_blocks_reverse`: Performs a long sequence of word and long moves that copy values in the opposite direction between the same set of global variables and structure fields, restoring the state blocks and setting a pointer global to the address of a global variable.
- `perform_no_operation`: Performs a logical OR operation on register d0 with zero, resulting in no change to the register's value.
- `save_state_to_table`: Copies about sixteen 16-bit and 32-bit values from assorted global variables into fixed offsets of a table in memory and then returns.
- `update_frame_state_and_dispatch`: Clears a series of 16-bit values in a global structure, increments a counter, and if the counter reaches ten, resets it and updates two values from a table.
- `update_and_loop_indices`: Checks a global variable and, if non-zero, enters a loop that calls another routine to update a global pointer until a value is less than two, then sets a value at a hardware register and executes a second loop that calls another routine twenty-nine times.
- `copy_pending_state_to_live`: Clears a global variable, writes 15 to the DMA control register and calls another routine.
- `nullify_data_register_zero`: Performs a logical OR operation on data register zero with zero, effectively leaving the register unchanged.
- `render_sprite_batch`: Reads a sequence of bytes from a buffer, calculates memory offsets based on the byte values, and performs multiple Blitter operations to draw sprites using a loop.
- `process_keyboard_input`: Reads a byte from the keyboard serial register, performs a bitwise rotation and negation, stores the result in a global variable, and jumps to another routine.
- `clear_byte_at_offset`: Clears bit 7 of d0, stores the byte 0 at the memory location pointed to by a0 plus the offset in d0, and branches to an earlier instruction.
- `write_byte_at_offset`: Extends the sign of a word in d0 and stores the byte value of 255 at the memory location pointed to by a0 plus the offset in d0, then returns.
- `modify_memory_values`: Tests a bit in a memory location pointed to by a0, performs bitwise OR operations on values at specific offsets using d0 and a2, and moves a longword from a table into d0.
- `fill_tables_from_source`: Stores the high and low words of addresses derived from a global variable into a table in six-byte steps for five entries, then for each byte of a source string computes a table offset and copies 24 pairs of words from a source table into a destination buffer, skipping 6 words between each row.
- `compute_five_buffer_entries`: For five entries, reads a word from a table and stores its upper seven bits shifted right by one into a buffer byte, derives a second byte by adding a global variable and a constant to the high byte of the next table word, then stores a third and fourth byte built from shifted bit fields, advancing the buffer by 104 bytes per entry.
- `copy_offset_pairs_with_wrap`: Copies five pairs of words from a global table to a buffer, adding 280 to the first word and 128 to the second, using an index that advances by 14 bytes per entry; it then subtracts 2 from a global index and resets it to 98 when the result goes negative.
- `reset_audio_and_tables`: Sets a bit in a hardware register, searches through a table to find a specific byte, uses that byte to calculate addresses for a loop that fills a table with values, and finally clears several hardware registers and global variables.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `update_audio_channel_parameters`: Clears the interrupt request register, decrements four global 16-bit values without letting them go below zero, calls several routines, subtracts 2 from four other globals with the same floor, and then copies a 4-bit level into those globals for each set bit of a flag word before clearing that flag word.
- `update_audio_channels`: Increments a counter in a global variable and, upon reaching five, resets it and performs a series of updates to audio hardware registers via a sub-routine.
- `update_audio_and_dma_parameters`: Updates audio channel parameters and DMA settings by modifying values in a structure based on a command byte, including scaling a value via multiplication and updating hardware registers for four audio channels and the DMA controller.
- `increment_and_clear_counters`: Clears a longword, increments a longword in a global variable, and if that variable matches a constant, clears it and checks a word in another global variable, which it clears before looping back to the start of the routine.
- `update_sprite_state_and_dma`: Copies a 32-bit value from a table into a structure through a pointer, then branches on a 16-bit field at offset 26 of that structure; when the field is zero it fills in position and attribute fields from a second table indexed by the nibble taken from the byte at offset 0, otherwise it adds the increment to the position and loads the same fields.
- `wait_for_vblank`: Loops while the value at the video port register is zero, then loops again while it is non-zero, and finally waits for bit 0 of the register at offset 5 to be set before returning.
- `update_audio_volumes`: Checks four 16-bit values at specific offsets in a table; if a value is zero, it copies a corresponding 16-bit word from another location in that table to the corresponding audio volume register.
- `update_game_state_and_render_sprites`: Checks various status flags and compares values in a global variable to determine if a state change is required.
- `execute_conditional_sequence`: Performs a series of checks by calling another routine and comparing a value at an offset of a global variable, then updates several hardware registers and calls a function at a specific address if certain conditions are met.
- `tiny_ori_8`: Small routine of 1 instruction that merges 1 into d0.
- `process_pointer_and_data`: Compares a pointer in a global variable to a constant, writes a byte to a memory location, increments the pointer, performs bitwise operations on a value from the pointer, and stores a 16-bit result into a global variable.
- `process_conditional_data_updates`: Compares a value in a global variable to a constant and calls another routine that writes a byte to a memory location via a pointer, performs a bitwise operation, and increments that pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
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
- `return_immediately_stub`: The routine consists of a single return instruction followed by an unconditional branch, so it performs no work and returns to its caller immediately.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_29`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.

### Super-Twintris (raw code file, load address unknown)

- `initialize_program_flow`: Serves as an entry point that calls three other routines.
- `manage_library_access`: Forbids execution and opens a library through the operating system.
- `call_library_function`: Executes a library function call using a specific library offset.
- `access_hardware_registers`: Manipulates the CIAA port register and the video hardware vertical/horizontal position register.
- `read_keyboard_serial_2`: Interacts with the keyboard serial data register.
- `call_subroutine_and_process`: Executes another routine before completing its own sequence of instructions.
- `execute_short_sequence`: Performs a brief sequence of nine instructions.
- `execute_minimal_logic`: Performs a short sequence of eight instructions.
- `update_display_elements`: Updates graphical elements on screen by modifying memory bytes at specific offsets based on counter values, and configures blitter DMA transfers for graphics rendering.
- `frag_cmpi_blt_bgt_subi_lsl_move_bra`: Short code fragment that compares d0 with 2000, then branches if the comparison was less, then compares d0 with 2127, then branches if the comparison was greater, then subtracts 2000 from d0, then shifts d0 left by 1, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `update_display_elements_3`: Updates display elements by setting various hardware registers and performing DMA control operations.
- `enable_dma_channel_and_load_buffer`: When a global flag is non-zero and a global counter is below a value from a table indexed by the d0 word, it sets the DMA control bit for that counter, then stores a sequence of 16-bit values from the table into a buffer and returns.
- `render_text_tiles_with_blitter`: Converts a zero-terminated byte string: bytes below 32 are loaded into a bit buffer register, while bytes 32 and above each select a 20-column tile from a table, which is drawn into the bitplane memory using repeated blitter operations with the blitter wait loop.
- `setup_text_rendering`: Initializes text rendering parameters by setting a global word to zero, writing the character '0' to a global byte, copying a value from another global location to a global byte, adding 48 to that byte, and then calling another routine to process the text buffer.
- `advances_scroll_and_blits_rows`: Adds a global step value to a scroll offset with wrap-around at 2048, then sets blitter control, modulo and masking registers.
- `blit_four_rows_with_mask`: Programs the blitter with a 16-bit output modulo, source and destination offsets and a fixed first/last word mask, then runs four blitter passes of 3-row size, each step advancing the source and destination pointers and waiting until the blitter is idle.
- `blit_rows_until_bit_clear`: Sets up the blitter with fixed modulo and mask registers and runs up to two blit passes, advancing the destination pointer by a row stride each time.
- `adjust_color_components`: Reads vertical position registers and waits for specific screen conditions, then performs color component calculations by multiplying values from a table with a scaling factor and stores the results back to color registers.
- `update_display_elements_2`: Processes display element updates by clearing several global words, performing multiplication and division operations on a register value, calling multiple routines to handle blitter operations and audio updates, and updating various global variables with values from other global locations.
- `update_blitter_bit_and_dma`: Clears one bit in a global flag byte selected by the low bits of a global value, decrements a non-zero global counter and clears it at zero, then writes a DMA control value and a delay loop, otherwise it fills a three-row block of bytes in a buffer using bit tests on a global word before calling another routine.
- `update_dma_control`: Updates a global variable by clearing a specific bit based on a value from another global variable.
- `blit_masked_pair_rows`: Decrements a global counter by five, derives a row offset from a scaled value in the 16-bit argument register and a global base, and runs four blitter operations that copy with 30-byte modulos, writing all-ones into a blitter data register before each start and waiting for the blitter to finish.
- `update_shift_register`: Loads a value from a global location, calculates an index into a data table, reads two bytes from that location, updates an index counter, performs bitwise operations on the loaded values, and stores the result back to the global location.
- `clear_four_rows_via_blitter`: Configures the blitter for a constant-zero fill with fixed modulo and control values, then runs four blit operations of a fixed size, advancing the destination pointer by a row stride and waiting for each to complete.
- `copy_state_blocks`: Performs a large series of 16-bit and 32-bit moves between various global variables and structures, including updating a pointer and a constant value.
- `copy_memory_blocks`: Copies multiple 16-bit and 32-bit values between different memory locations, updating various global variables with data from other global variables in a systematic pattern of memory transfers.
- `transfer_data_blocks`: Copies multiple 16-bit and 32-bit values from one set of memory locations to another, performing a series of memory-to-memory transfers for various global variables.
- `update_game_state`: Updates internal game state variables including a counter and table indices, clears multiple global variables, and prepares for rendering or audio operations based on the counter value.
- `handle_vblank_sync`: Manages vertical blank synchronization by checking a global word value, performing conditional operations based on register comparisons, calling routines to handle audio and display updates, and configuring DMA control registers with specific bit patterns.
- `render_text_tiles`: Processes character codes from a buffer to configure and execute blitter transfers for rendering text tiles, updating DMA control registers and handling multiple tile iterations with specific bit patterns.
- `copy_tile_data`: Copies tile data from a source buffer to a destination buffer, processing multiple tiles in a loop while updating pointers and performing arithmetic operations on coordinates.
- `update_audio_channels_2`: Writes audio channel data to global variables based on values from a table, including volume and frequency settings, then returns.
- `update_dma_parameters`: Updates DMA parameters by loading values from tables and storing them into DMA control registers, then decrements a counter and resets it to a maximum value when it reaches zero.
- `handle_audio_initialization`: Initializes audio system by setting up volume registers, clearing audio buffers, and configuring various audio channel parameters while also managing joystick input status.
- `reset_audio_channels`: Clears audio volume registers for four channels, sets a DMA control register to enable specific channels, and performs decrement operations on several global variables while updating audio parameters based on flag checks.
- `handle_audio_update`: Manages audio updates by decrementing timers, calling various audio update routines, and setting up timer values based on bit testing results from a global flag register.
- `update_audio_parameters`: Updates audio parameters for a sound channel based on input values and writes the results to audio control registers, with boundary checks and table lookups.
- `update_channel_volume_and_period_2`: Updates audio channel volume and period settings by reading from specific memory locations and writing to audio hardware registers based on conditional checks.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `update_channel_volume_and_period`: Reads the effect nibble in the low four bits of the byte at offset 2 of a structure in a6 and, depending on its value, adds or subtracts a volume or period step from a 16-bit field at offset 22 or 18, clamps it to a limit, and writes the result to a field of the structure in a5.
- `update_audio_channel_2`: Configures audio channels by setting up length and channel registers, performing loop operations to update multiple audio parameters, and managing DMA control for audio output.
- `increment_and_clear_counters_2`: Repeatedly clears a longword global variable and increments another, resetting the incremented value to zero when it equals a second global variable, then clears a third global variable and repeats until that variable is zero, at which point it returns.
- `update_audio_channel`: Processes audio channel data, updates volume and period values, and configures DMA settings for sound output.
- `wait_for_vblank_bit`: Spins while the high byte of the video position register is zero, then spins while it is non-zero, and finally loops until bit 0 of the low byte of that register is set before returning.
- `update_audio_volumes_2`: For each of the four audio channels, if a particular 16-bit flag in a global variable is zero, it copies a 16-bit value from a second global variable into that channel's volume register.
- `update_game_state_2`: Updates game state variables including counters, positions, and memory buffers based on input and internal logic, then configures blitter registers for DMA transfers.
- `setup_blitter_transfer`: Configures multiple blitter control registers including depth, modulo, address, control words, and size for bit-block transfer operations.
- `check_input_flags`: Reads input state bytes from a table and sets specific bits in a global variable based on whether the corresponding table entries are non-zero.
