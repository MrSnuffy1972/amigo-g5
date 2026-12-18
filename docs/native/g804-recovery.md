# Game 804 (Supremacy v1.1 1384): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00804). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3499651 top-level bytes in 29 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 17 of 17 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 237 of 237 named (0 author symbols), 237 of 237 described (64 by rule, 91 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1059 of 1059 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 661504 bytes, 129 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5670 of 5671 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 894100 |
| code | 25398 |
| data | 2580147 |
| padding | 6 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 140 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 75 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 855 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 93 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 45 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 780 | 42 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| DIEM (raw code file, load address unknown) | 1 | 1126 | 42 |
| GAM1 (raw code file, load address unknown) | 1 | 25 | 4 |
| GAM2 (raw code file, load address unknown) | 1 | 1330 | 37 |
| INT2 (raw code file, load address unknown) | 1 | 844 | 17 |
| Main (raw code file, load address unknown) | 1 | 804 | 29 |

## Cases handled

- Supremacy_v1.1_1384/Supremacy_v1.1_1384.hdf: hard-disk image (AmigaDOS OFS, 3776 blocks): its filesystem parses and all 16 files in it are byte-identical to the extracted tree Supremacy_v1.1_1384_hdf, which is recovered file by file; no block outside the filesystem holds data
- runtime segment an address: 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 75 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 634 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Supremacy_v1.1_1384/Supremacy_v1.1_1384.hdf: 71 executed PCs whose RAM was overwritten before any snapshot match its bytes 20496-21056: recovered as a unit run at an address
- Supremacy_v1.1_1384/Supremacy_v1.1_1384.hdf: 45 executed PCs whose RAM was overwritten before any snapshot match its bytes 23056-23248: recovered as a unit run at an address
- Supremacy_v1.1_1384/Supremacy_v1.1_1384_hdf/Supremacy/SupremacyData/GAM2: 3 executed PCs whose RAM was overwritten before any snapshot match its bytes 73936-74000: recovered as a unit run at an address
- Supremacy_v1.1_1384/Supremacy_v1.1_1384_hdf/Supremacy/SupremacyData/Main: 161 executed PCs whose RAM was overwritten before any snapshot match its bytes 0-3104: recovered as a unit run at an address
- 5 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 3 first-run image unit(s) in 1 version group(s); 100 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Supremacy_v1.1_1384/Supremacy_v1.1_1384_hdf/Supremacy/SupremacyData/DIEM: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Supremacy_v1.1_1384/Supremacy_v1.1_1384_hdf/Supremacy/SupremacyData/GAM1: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Supremacy_v1.1_1384/Supremacy_v1.1_1384_hdf/Supremacy/SupremacyData/GAM2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Supremacy_v1.1_1384/Supremacy_v1.1_1384_hdf/Supremacy/SupremacyData/INT2: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Supremacy_v1.1_1384/Supremacy_v1.1_1384_hdf/Supremacy/SupremacyData/Main: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+displacement, 1 immediate+address
- 4 never-loaded region(s), 657408 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_disk_and_dma` (runtime segment an address (from file Main +an address)): Conditionally writes to the disk length, sync, DMA control, and interrupt request registers to configure disk drive operations and DMA channels. Kind: disk hardware/sync configuration check. Pass path: the code continues to the next instruction (st.b an address.l) after the bsr.w an address call.
- `configure_dma_channels` (runtime segment an address (from file Main +an address)): Checks a global variable and, if negative, writes specific values to it. Kind: disk hardware/track validation. Pass path: sub_0900 (branch after trap #an address).
- `toggle_ciab_bit` (runtime segment an address (from file Main +an address)): Calls a wait routine, toggles bit 7 of a global variable related to CIAB port B, and calls another routine. Kind: disk hardware status check (CIAB_PRB). Pass path: the branch/instruction immediately following the call (likely the path that continues normal execution if the bit is in the expected state).
- `toggle_ciab_bits_1` (runtime segment an address (from file Main +an address)): Calls a wait routine, toggles bits 1 and 7 of a global variable related to CIAB port B, and calls another routine. Kind: disk hardware/CIAB_PRB check. Pass path: the branch following the btst.b #an address, an address.l instruction (likely the non-beq path).
- `parse_asset_table_and_load_data` (runtime segment an address (from file Main +an address)): Iterates through a data structure to locate a specific entry marked by a signature, then validates a checksum for a block of data. Kind: checksum and asset table validation. Pass path: return 0.
- `initialize_disk_dma_2` (GAM2 (raw code file, load address unknown)): Checks a global variable and if it's negative, clears a disk length register, writes a constant to a CIA port register, XORs a byte from memory with 128 and writes the result to the same CIA port, then sets multiple hardware registers including DMA control, interrupt request, and disk sync values. Kind: disk hardware/sync timing check. Pass path: the branch where DAT_0007cd0e is not -1 (the code inside the if block executes).
- `setup_disk_dma` (GAM2 (raw code file, load address unknown)): Checks a global variable and, if negative, writes specific values to the disk length register, CIAB port B register, and DMA control register to enable channels. Kind: disk hardware/track validation. Pass path: the branch following the call where the hardware registers are correctly initialized and the subsequent data load proceeds.
- `toggle_ciab_bit_2` (GAM2 (raw code file, load address unknown)): Calls a wait routine, toggles bit 7 of a global variable related to CIAB port B, and calls another routine. Kind: disk hardware/register check. Pass path: sub_11E6E.
- `toggle_ciab_bits_1_2` (GAM2 (raw code file, load address unknown)): Calls a wait routine, toggles bits 1 and 7 of a global variable related to CIAB port B, and calls another routine. Kind: disk hardware/register check. Pass path: the branch at an address (beq.b an address).
- `load_and_parse_data_blocks` (GAM2 (raw code file, load address unknown)): Initializes disk DMA and waits for a disk interrupt, then searches a memory table for specific marker values to identify data block structures. Kind: checksum and data structure validation. Pass path: return 0.
- `configure_disk_and_dma_2` (Main (raw code file, load address unknown)): Conditionally writes to the disk length, sync, DMA control, and interrupt request registers to configure disk drive operations and DMA channels. Kind: disk hardware/sync check. Pass path: the branch following the bsr.w an address call (likely the instruction at an address or the subsequent logic flow).
- `control_disk_port_and_dma` (Main (raw code file, load address unknown)): Writes the CIA B port B register together with the disk length and DMA control registers. Kind: disk hardware/track validation. Pass path: sub_0658 (branch an address).
- `update_cia_b_port_bits` (Main (raw code file, load address unknown)): Uses the CIA B port B register and calls two other routines. Kind: disk hardware/status check (CIAB_PRB). Pass path: bra.b an address.
- `access_ciab_register` (Main (raw code file, load address unknown)): An eleven-instruction routine that accesses the CIAB port B data register and calls two other routines. Kind: disk hardware/track check. Pass path: bra.b an address.
- `setup_boot_disk_and_blitter` (Main (raw code file, load address unknown)): References the text SUP.boot and touches the blitter registers, bitplane pointer, disk pointer and length, interrupt and DMA registers, and the CIA A and CIA B port registers. Kind: disk hardware/track validation check. Pass path: bpl.b an address.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_three_subroutines`: The decompiler timed out, so only the listed facts are known: a 19-instruction routine that makes three calls and runs in the reference run.
- `apply_xor_run_length_patch`: Writes return and jump opcodes into a scratch area, then walks a run-length encoded byte stream and XORs each decoded byte into a code address, advancing through the target region.
- `patch_code_after_library_call`: Calls a library vector with a fixed argument set and returns early when it reports zero.
- `return_immediately`: The routine performs a return instruction to exit execution.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `check_library_and_return_input`: Stores the input character plus the ASCII value of one into a code slot and calls a library function.
- `return_with_extended_parameter`: The routine returns the input parameter combined with a constant value.
- `call_function_pointer_table`: It adds the ASCII value of '1' to a byte in a register, uses the result to index a table of function pointers, and calls the selected function.
- `handle_win_magic`: Checks if a register value matches a specific magic number (a fixed address).
- `return_without_action`: Consists only of a return instruction, so calling it does nothing.
- `stub_return_only`: Consists solely of a return instruction, performing no data manipulation or hardware access.
- `modify_memory_via_pointer`: The routine performs a bitwise OR operation on a word at a location pointed to by a register.
- `tiny_move`: Small routine of 1 instruction that copies d0 to -(a7).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `apply_xor_run_length_patch_2`: Applies a run-length encoded XOR patch: from a stream it reads byte values and zero-run lengths, XORing each decoded byte into code at a base address derived from the routine's first input word.
- `set_color_then_apply_patch`: Writes zero and a fixed value to a global, calls one routine, then applies the same run-length XOR patch to a code area.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_decode_buffer`: Computes a buffer length from a shifted size field, clears that many bytes, calls a routine to decode data into the buffer, and zero-fills any space left up to the end pointer.
- `decode_lzss_stream`: Clears a 4096-byte ring window, then decodes an LZSS-style stream: literal bytes are written to the output and the window, while back-references copy earlier window bytes using a position and a length.
- `compare_register_values`: Compares two register values and returns in either case, leaving all data unchanged.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_channels`: Clears a block of globals, then loads four audio channel pointers and lengths: each of the four channels gets the same sample address and a length of 16, using a table entry chosen by the input.
- `call_five_routines_in_order`: Calls five other routines in turn and returns, with no other work visible.
- `decode_music_module_commands`: Reads command bytes from a music sequence stream, handling restart, end, tempo and volume style commands and note bytes that index a frequency table, and updates the playback state for each channel.
- `update_audio_channel_registers`: Waits until a global value equals the tilde character, then for four audio channels copies a pointer and length into the channel registers, or resets the channel to a default sample when a flag is set.
- `select_channel_sample_configuration`: Selects per-channel sample data from global tables based on object state flags, copies eight longwords of sample configuration into a channel buffer, and sets the volume and period words for the channel.
- `check_flag_and_set_byte`: Sets a status byte to one when a flag bit is set, a global value is nonzero and a counter word is zero, and to zero otherwise.
- `update_structure_from_table`: Sets a state byte from a flag; otherwise it looks up timing words from a table using the nibbles of two source bytes, storing a default when a nibble is zero, and copies a fixed value into the structure.
- `advance_accumulator_phases`: Advances a 16-bit accumulator by a rate value, converting it to a whole-number output in steps of one thousand.
- `scale_value_by_nibble`: Multiplies a state word by four and by one more than the high nibble of a source byte, shifts the product right by six bits, and stores it in a state word.
- `initialize_channel_fields`: When a source byte is nonzero, sets two fields from the nibbles of that byte, sets a mid-range level and clears a flag, then calls two routines.
- `step_level_toward_limit`: Moves a level byte up or down by a step value until it reaches a limit derived from a second field, toggling a direction flag and calling a routine each time the direction reverses.
- `calculate_scaled_difference`: Looks up two table values at an index derived from a source byte, subtracts them, multiplies the difference by a level from a state field, divides by 48, and stores the result in a state word.
- `adjust_state_counter`: When one state word is not greater than another, counts a delay byte down and reloads it from a stored value, then increments or decrements a state counter kept within the range zero to fourteen.
- `extract_nibble_value`: Takes the high nibble of a source byte, shifts it into a lower position and stores it in a state byte.
- `decrement_state_counter`: Counts a state byte down by one while it is nonzero.
- `initialize_timer_values`: When a source byte is nonzero, derives a scaled threshold word and a counter value from its nibbles and sets a mode byte from one flag bit.
- `compute_clamped_sum`: Adds several state bytes with a sign chosen by a flag, then stores the sum only when it lies within a fixed window.
- `decode_pointer_record_fields`: Reads a record through a stored pointer.
- `update_progress_state`: Advances a progress state using stored values and limits, stepping a level toward a target by a step value and returning the new level byte.
- `compute_scaled_output_word`: Selects an output value from a mode byte: in mode zero it copies a state byte, otherwise it accumulates a 32-bit counter in steps and stores the state byte scaled by the counter divided by one thousand, clamped at a fixed limit.
- `reset_counter_and_output`: Sets a 32-bit counter to one thousand and stores the state byte shifted right by six into an output word.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_immediately_3`: This routine is empty and returns immediately to its caller.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_immediately_2`: The routine is empty and performs no operations before returning.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_delta`: Processes input movement and button states by accumulating changes into a global variable and clamping the result.
- `configure_cia_timers`: Writes specific values to CIAA and CIAB control, interrupt, and timer registers to initialize hardware timing and interrupt handling, and manipulates the global interrupt enable register.
- `clear_interrupt_flags`: The routine checks and clears specific bits in the CIAB interrupt control register and the global interrupt request register, then sets a memory flag.
- `update_global_state`: Reads a byte from a global variable, resets it, and performs conditional updates and branching based on the original value and bitwise checks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `perform_bit_stream_copy`: Processes a bit stream to copy data between memory locations using a loop that handles bit shifts and byte transfers.
- `compare_register_values_2`: Compares the values held in two registers and returns control to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_bit_stream`: Performs complex bit manipulation and data shifting, copying values between a table and a memory buffer through a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_decrypt_assets`: Configures CIA timers, display hardware, and DMA controllers before executing a series of subroutines that load data.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `return_from_subroutine_2`: This routine is empty and performs no operations before returning.
- `update_status_flags`: Checks specific bits in a global variable and updates the variable to a new constant value based on which bits are currently set.
- `wait_for_interrupt_flag`: Polls a global variable until a specific bit is set, then clears that bit.
- `write_pot_register`: Writes a specific value to a hardware register.
- `check_global_zero`: Compares a global variable against zero through multiple checks and returns if the value is zero.
- `check_global_value`: Compares a global variable against a value and returns.
- `nop_padding_sequence`: This routine is empty and performs no operations.
- `check_zero_status`: Compares a global variable against zero and returns the result.
- `read_keyboard_serial`: The routine reads from the CIAA serial data register and processes the bit stream to determine keyboard input status, storing the result in a global variable.
- `process_joystick_input`: The routine reads joystick and mouse data from CIAA and POTGOR registers, processes button states and movement deltas, and updates global variables with clamped input values.
- `configure_cia_timers_2`: Writes specific values to CIAA and CIAB control, interrupt, and timer registers to initialize hardware timing and interrupt handling.
- `run_nested_routines`: Calls another routine and enters a loop that updates a global variable and calls another routine based on the return value.
- `execute_loop_logic`: Sets a global variable to a constant value and enters a loop that calls another routine and checks a global variable.
- `process_conditional_loop`: Polls a global variable in a loop and performs conditional logic involving a constant and another routine.
- `wait_for_zero`: Polls a global variable in a loop until its value becomes zero.
- `clear_interrupt_status_flags`: Checks and clears specific bits in the interrupt control and interrupt request registers, then updates a global flag.
- `process_ciaa_interrupts`: Reads keyboard serial data and manipulates global variables based on bit flags in the CIAA interrupt control register.
- `initialize_display_hardware`: The routine configures multiple copper list registers, display window registers, and DMA control registers to set up the graphics display and enable interrupts.
- `nop_padding_byte`: This routine is empty and consists of a single instruction that performs no operation.
- `halt_cpu_execution`: The routine enters an infinite loop that performs no operations, effectively stopping the processor from executing further instructions.
- `wait_for_zero_2`: The routine executes a trap and then enters a loop that waits for a global variable to become zero.
- `wait_for_zero_3`: Repeatedly calls itself until a global variable reaches zero.
- `copy_block_data`: The routine copies several words and bytes from a source pointer into global variables, including a calculated value derived from a byte in the source block.
- `process_table_entries`: Iterates through a table of entries, copying blocks of data and performing calculations based on byte values and global variables.
- `execute_indirect_jump`: Evaluates a return value and performs an indirect jump to a location stored in a jump table.
- `verify_data_block_integrity`: Checks if a data pointer is null; if so, it initializes a global variable and calls helper routines.
- `parse_and_copy_asset_table`: Iterates through a linked list or table of data structures to locate a specific entry, then calculates a destination address and performs a block memory copy of the identified data.
- `configure_disk_and_dma`: Conditionally writes to the disk length, sync, DMA control, and interrupt request registers to configure disk drive operations and DMA channels.
- `configure_dma_channels`: Checks a global variable and, if negative, writes specific values to it.
- `process_cia_port_data`: Reads and processes data from the CIAA port A register, performing bitwise operations and conditional checks on the input values.
- `toggle_ciab_based_on_input`: Checks a bit in a global variable and, based on the result, calls other routines and toggles either bit 7 or bits 1 and 7 of a global variable.
- `check_button_status`: Checks a bit in a global variable and, if set, performs a bitwise operation on another variable through a routine call.
- `toggle_ciab_bit`: Calls a wait routine, toggles bit 7 of a global variable related to CIAB port B, and calls another routine.
- `conditionally_execute_and_update`: If a specific bit in a global variable is set, the routine calls another routine twice and updates the global variable with a bitwise XOR operation.
- `toggle_ciab_bits_1`: Calls a wait routine, toggles bits 1 and 7 of a global variable related to CIAB port B, and calls another routine.
- `overwrite_global_values`: Compares a byte to a global variable and then performs a series of writes to that global variable.
- `copy_data_blocks`: Copies multiple 128-byte blocks from source addresses defined in a table to a destination pointer, iterating through entries.
- `parse_asset_table_and_load_data`: Iterates through a data structure to locate a specific entry marked by a signature, then validates a checksum for a block of data.
- `decode_huffman_data_2`: Initializes a buffer with zeros and then enters a loop to decode bitstream data.
- `check_register_bounds`: Compares the value in one register against another and returns if the first is smaller than the second.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jmp`: Short code fragment that copies 512 to a fixed memory address, then jumps to another point in the code.

### DIEM (raw code file, load address unknown)

- `frag_movea_cmpi_bne_addi_move_jmp`: Short code fragment that copies the memory at an offset from a5 to a1, then compares the memory at a1 with 252, then branches if the last result was not zero, then adds 1 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `process_command_byte_a1`: Compares the byte at a1 with 254; if not equal it branches to another routine.
- `frag_cmpi_beq_rts`: Short code fragment that compares the memory at an offset from a5 with 0, then branches if the last result was zero, then compares the memory at an offset from a5 with 1, then branches if the last result was zero, then returns.
- `check_offset_42_direction`: Clears d1, then compares the byte at offset 42 from a5 with 15; if equal it branches away.
- `frag_eori_jsr_jmp`: Short code fragment that exclusive-ors 1 into the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `frag_move_sub_cmp_bhi_rts`: Short code fragment that copies the memory at an offset from a5 to d1, then copies 128 to d2, then subtracts d1 from d2, then compares d2 with the memory at an offset from a5, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a5 to d0, then subtracts d0 from the memory at an offset from a5, then returns.
- `compute_distance_from_table`: Clears d0, d1, and d2, loads the byte at offset 55 from a5 into d0, shifts it left by one, and compares against 112.
- `frag_move_subi_clr_btst_beq_cmpi_jmp`: Short code fragment that copies the memory at an offset from a5 to d2, then subtracts 112 from d2, then clears d3, then tests bit 0 of the memory at an offset from a3, then branches if the last result was zero, then compares the memory at an offset from a5 with 0, then branches if the last result was zero, then copies the memory at an offset from a5 to d3, then jumps to another point in the code.
- `update_timer_and_direction`: Loads a byte from an absolute address into d3; if nonzero, shifts right by four, adds to d2, multiplies with d1, divides by 48, and stores the result at offset 120 in a5.
- `update_scroll_and_view_state`: Extracts a value from byte 6 of the structure in a3 by masking with 240 and shifting right 2, storing it at offset 47 of the structure in a5.
- `frag_cmpi_beq_subi_rts`: Short code fragment that compares the memory at an offset from a5 with 0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then returns.
- `handle_input_and_dialog_state`: Calls a subroutine via absolute address and returns.
- `accumulate_offset_31_value`: Clears d0, d1, and d2.
- `frag_move_addi_add_cmpi_beq_jmp`: Short code fragment that copies the memory at an offset from a5 to d0, then adds 4096 to d0, then adds the memory at an offset from a5 to d0, then compares d1 with 0, then branches if the last result was zero, then adds the memory at an offset from a5 to d0, then jumps to another point in the code.
- `clamp_scroll_value_to_range`: Subtracts the byte at offset 54 in a5 from d0; if that byte is zero it increments d0 by one.
- `parse_command_fd_byte`: Sets offset 55 in a5 to two and returns.
- `update_scroll_position_from_direction`: Checks whether the byte at offset 56 is nonzero; if zero it branches away.
- `frag_subi_move_sub_rts`: Short code fragment that subtracts 1 from the memory at an offset from a5, then copies 112 to d0, then subtracts the memory at an offset from a5 from d0, then copies 128 to d1, then subtracts d0 from d1, then copies d1 to the memory at an offset from a5, then returns.
- `frag_subi_rts`: Short code fragment that subtracts 1 from the memory at an offset from a5, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to the memory at an offset from a5, then returns.
- `frag_move_cmp_beq_add_cmpi_bhi_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then compares d0 with the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then compares the memory at an offset from a5 with 144, then branches if the comparison was higher (unsigned), then returns.
- `frag_clr_move_subi_addi_rts`: Short code fragment that clears d0, then copies the memory at an offset from a5 to d0, then subtracts 144 from d0, then adds 128 to d0, then copies d0 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then returns.
- `load_pointer_from_table_index`: Clears offset 56 in a5, advances the pointer at offset 12 by four, and returns.
- `update_vertical_position_with_bounds`: Checks that the longword at offset 8 is nonzero and tests bit 2 of the byte at offset 78.
- `frag_sub_clr_move_eori_jmp`: Short code fragment that subtracts the memory at an offset from a1 from d0, then clears d2, then copies the memory at an offset from a1 to d2, then subtracts d0 from d2, then copies d2 to the memory at an offset from a5, then exclusive-ors 1 into the memory at an offset from a5, then jumps to another point in the code.
- `frag_movea_clr_move_cmpi_bne_jmp`: Short code fragment that copies the memory at an offset from a5 to a1, then clears d0, then copies the memory at an offset from a5 to d0, then compares an indexed entry from a1 with 255, then branches if the last result was not zero, then copies an indexed entry from a1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_addi_move_jmp`: Short code fragment that adds 2 to the memory at an offset from a5, then copies an indexed entry from a1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies an indexed entry from a1 to the memory at an offset from a5, then returns.
- `update_level_progression`: Updates level progression counters by decrementing a value, reading from a lookup table, and performing arithmetic operations to adjust position data.
- `initialize_audio_and_dma_channels`: Toggles bit 0 of byte 62 in the a5 structure and computes a value from the byte at a1 into offset 33.
- `read_two_buffer_streams`: Checks if offset 64 in a5 is zero; if so branches away.
- `frag_move_addi_jmp`: Short code fragment that copies the memory at a2 to the memory at an offset from a5, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_subi_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_subi_jmp_2`: Short code fragment that subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addi_jmp_2`: Short code fragment that copies the memory at a2 to d0, then adds 1 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `check_state_byte_and_threshold`: Compares the byte at offset 94 in a5 against zero and one, branching to different code paths for each match.
- `frag_move_addi_sub_cmpi_bhi_clr_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then adds 1000 to d0, then subtracts the memory at an offset from a5 from d0, then compares d0 with 1000, then branches if the comparison was higher (unsigned), then clears the memory at an offset from a6, then returns.
- `scale_value_by_1000_ratio`: Subtracts 1000 from d0 and stores the result at offset 90 in a5.
- `frag_move_jmp_2`: Short code fragment that copies 1000 to d0, then jumps to another point in the code.
- `process_joystick_input_events`: Reads the low nibble of a byte at offset 4 in a3 to select an action: zero clears a pointer at offset 124, one through four index into a table at a fixed address and load fields at offsets 119, 35, and 28 from the selected entry.

### GAM1 (raw code file, load address unknown)

- `frag_or_sub_add_rts`: Short code fragment that merges d5 into d0, then subtracts the memory at a5 (advancing a5) from d5, then adds 45160 to d0, then returns.
- `manipulate_bytes_and_toggle_bits`: Reads a byte from the address in a0 with post-increment, masks d0 with d2, copies a0 into d0, then ANDs d0 onto the stack.
- `frag_move_sf_negx_addq_rts`: Short code fragment that copies a4 to the memory at a2 (advancing a2), then clears the memory just below a4 (moving a4 down), then negates the memory just below a4 (moving a4 down) with the extend flag, then adds 7 to the memory at a3, then returns.
- `frag_asr_move_addx_cmp_sub_roxr_rts`: Short code fragment that shifts d0 right by d4, then copies d0 to d6, then adds d7 and the extend flag to d7, then compares d6 with d0, then subtracts a1 from d0, then rotates d5 right through the extend flag by 3, then returns.

### GAM2 (raw code file, load address unknown)

- `wait_for_interrupt_flag_2`: Polls a global variable until a specific bit is set, then clears that bit.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 65280 to a fixed memory address, then returns.
- `test_multiple_status_flags`: Tests four specific bytes at global memory locations and returns with the carry flag set if a specific byte is non-negative and all other tested bytes are zero; otherwise it returns with the carry flag cleared.
- `frag_bsr_bcs_rts`: Short code fragment that calls test_multiple_status_flags, then branches if the carry flag is set, then returns.
- `process_keyboard_input`: Reads a byte from a CIA register, clears it, writes a constant to another CIA register, inverts the read value, and stores the result in a global variable with conditional updates.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `read_joystick_and_mouse_data`: Processes joystick and mouse input data from hardware registers, performs bit manipulation on movement values, and stores computed results in global variables while setting bits based on various conditions.
- `configure_cia_timers_and_interrupts`: Initializes CIA timer registers with specific values and enables interrupts by writing to a control register, then performs additional writes to various hardware registers.
- `frag_move_lsr_st_rts`: Short code fragment that copies 17 to a fixed memory address, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then copies 73 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `process_cia_interrupt`: Tests a memory location and returns immediately if it's non-zero.
- `configure_blitter_and_display`: Writes various values to hardware registers including display control, DMA, and interrupt registers, and sets a copper pointer to a specific address.
- `frag_st_tst_bne_clr_move_rts`: Short code fragment that sets a fixed memory address to all ones, then tests a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then copies 416 to a fixed memory address, then returns.
- `trap_and_wait_for_interrupt_clear`: Executes a trap instruction and then enters a loop that calls a stop routine if a global variable is non-zero, eventually clearing that global variable and returning via an interrupt return instruction with specific values written to the interrupt mask register.
- `frag_move_rts_3`: Short code fragment that copies 256 to the status register, then returns.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls trap_and_wait_for_interrupt_clear, then returns.
- `frag_movem_bsr_clr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then clears a fixed memory address, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_clr_move_rte`: Short code fragment that clears a fixed memory address, then copies 64 to a fixed memory address, then returns from the exception.
- `frag_move_rte`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `copy_block_data_3`: The routine copies several words and bytes from a source pointer into global variables, including a calculated value derived from a byte in the source block.
- `execute_indirect_jump_2`: Evaluates a return value and performs an indirect jump to a location stored in a jump table.
- `validate_data_blocks`: Compares memory data blocks using a loop that decrements a counter, returns immediately if any byte comparison fails, otherwise returns zero.
- `search_and_copy_data_block`: Searches a table for a specific longword value, then calculates a source address based on a byte at an offset and performs a block memory copy to a destination address.
- `initialize_disk_dma_2`: Checks a global variable and if it's negative, clears a disk length register, writes a constant to a CIA port register, XORs a byte from memory with 128 and writes the result to the same CIA port, then sets multiple hardware registers including DMA control, interrupt request, and disk sync values.
- `setup_disk_dma`: Checks a global variable and, if negative, writes specific values to the disk length register, CIAB port B register, and DMA control register to enable channels.
- `process_input_data`: Reads a word from memory, tests a bit in a CIA register, and if the bit is clear, calls another routine and returns immediately.
- `toggle_ciab_port_bits_2`: Checks a bit in the CIAA port A register and toggles specific bits in a global variable related to CIAB port B based on the result.
- `frag_btst_beq`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was zero.
- `toggle_ciab_bit_2`: Calls a wait routine, toggles bit 7 of a global variable related to CIAB port B, and calls another routine.
- `frag_btst_beq_2`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was zero.
- `toggle_ciab_bits_1_2`: Calls a wait routine, toggles bits 1 and 7 of a global variable related to CIAB port B, and calls another routine.
- `overwrite_global_values_2`: Compares a byte to a global variable and then performs a series of writes to that global variable.
- `copy_data_blocks_2_2`: Compares input values with a global variable, and if they differ, calls another routine to update game state.
- `load_and_parse_data_blocks`: Initializes disk DMA and waits for a disk interrupt, then searches a memory table for specific marker values to identify data block structures.
- `decode_huffman_data`: Initializes a buffer with zeros and then enters a loop to decode data.
- `compare_memory_addresses`: Compares two memory addresses and returns immediately if the first is less than or equal to the second, otherwise it does nothing.
- `select_table_entry_by_nibble`: Reads the low nibble of the byte at offset 4 of the structure in a3; if nonzero, subtracts one, multiplies by four to index into a global table at absolute address, stores the resulting long pointer at offset 124 of the structure in a5, sets the byte at offset 34 to 4, then copies bytes from offsets 1, 2 and 3 of the pointed-to entry into offsets 119, 35 and 28 of the a5 structure respectively.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5, then returns.

### INT2 (raw code file, load address unknown)

- `frag_movea_cmpi_bne_addi_move_jmp_2`: Short code fragment that copies the memory at an offset from a5 to a1, then compares the memory at a1 with 252, then branches if the last result was not zero, then adds 1 to the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `handle_port_one_joystick_input`: Checks whether a byte at the pointer in a1 equals 254; if not it branches away.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares the memory at an offset from a5 with 0, then branches if the last result was zero, then compares the memory at an offset from a5 with 1, then branches if the last result was zero, then returns.
- `compare_scroll_position_bounds`: Clears d1, then checks whether the byte at offset 42 equals 15 or the byte at offset 46 is nonzero, branching out if either condition holds.
- `frag_eori_jsr_jmp_2`: Short code fragment that exclusive-ors 1 into the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `decrement_scroll_position_counter`: Loads a byte from offset 42 in a5 into d1, computes 128 minus that value into d2, and compares it against the unsigned byte at offset 44.
- `lookup_table_entry_by_index`: Clears d0, d1, and d2, then loads the byte at offset 55 into d0 and shifts it left by one.
- `compute_speed_from_position`: Loads the byte at offset 44 in a5 into d2 and subtracts 112.
- `compute_speed_and_adjust_throttle`: Reads a byte from a global address into d3; if nonzero it shifts right by four, adds to d2, multiplies by d1, divides by 48, and stores the result as a word at offset 120 in a5.
- `frag_clr_move_andi_lsr_rts`: Short code fragment that clears d1, then copies the memory at an offset from a3 to d1, then masks d1 with 240, then shifts d1 right by 2, then copies d1 to the memory at an offset from a5, then returns.
- `frag_cmpi_beq_subi_rts_2`: Short code fragment that compares the memory at an offset from a5 with 0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then returns.
- `initialize_speed_from_joystick`: Calls a subroutine through an absolute address then returns.
- `compute_vertical_scroll_position`: Clears d0, d1, and d2, reads bit 2 from the byte at offset 7 of a3 into d1, then loads the byte at offset 31 in a5 into d0.
- `frag_move_addi_add_cmpi_beq_jmp_2`: Short code fragment that copies the memory at an offset from a5 to d0, then adds 4096 to d0, then adds the memory at an offset from a5 to d0, then compares d1 with 0, then branches if the last result was zero, then adds the memory at an offset from a5 to d0, then jumps to another point in the code.
- `clamp_scroll_value_to_range_2`: Subtracts the signed byte at offset 54 from d0, then checks if that byte is zero.
- `process_event_queue_and_scroll`: Handles multiple event types dispatched from a pointer at offset 12 in a5: event byte 253 decodes joystick data into fields at offsets 56, 59, 57, 58, and 31; event byte 252 clears the direction field.

### Main (raw code file, load address unknown)

- `setup_cia_dma_and_interrupts`: The decompiler timed out, so only the listed facts are known: a 43-instruction routine at the start of a raw code region that writes the CIA control registers, the interrupt enable register and the DMA control register, and calls six other routines.
- `wait_for_interrupt_request`: The decompiler timed out, so only the listed facts are known: a six-instruction routine that reads and writes the interrupt request registers and is called from a small stub.
- `write_potgo_register`: The decompiler timed out, so only the listed facts are known: a three-instruction routine that touches the potentiometer control register and is called from a small stub.
- `invoke_two_subroutines`: The decompiler timed out, so only the listed facts are known: a 19-instruction routine that calls two other routines and is called from three places.
- `invoke_one_subroutine`: The decompiler timed out, so only the listed facts are known: a three-instruction routine that calls one other routine and is called from two places.
- `read_keyboard_serial_register`: The decompiler timed out, so only the listed facts are known: a 13-instruction routine that accesses the keyboard serial data register and its control register, and is called from one place.
- `read_joystick_and_mouse_ports`: The decompiler timed out, so only the listed facts are known: a 74-instruction routine that reads the joystick and mouse movement registers, the fire-button port and the potentiometer button register, and is called from one place.
- `configure_cia_timer_registers`: Writes specific values to CIAA and CIAB timer and control registers to configure timer intervals and interrupt settings.
- `wait_for_idle_state`: Polls a global variable in a loop until it becomes zero, effectively waiting for a specific system state to clear.
- `initialize_copper_and_dma`: Configures multiple copper list registers, display window dimensions, DMA control, and interrupt enable registers to set up the graphics and interrupt system.
- `set_background_color_and_dma`: Writes the background colour register and the DMA control register, where a set top bit enables DMA channels.
- `trap_and_wait_loop`: Executes a trap instruction and then loops until a global variable becomes zero, calling a stop routine if the variable is non-zero.
- `copy_block_data_2`: Copies several words and bytes from a source pointer into global variables, including a calculated value derived from a byte in the source.
- `chain_jump_table_entry`: A six-instruction routine that is called from a jump-table entry and from two unnamed routines.
- `verify_data_block_integrity_2`: Checks if a data pointer is null; if so, it initializes a global variable and calls helper routines.
- `handle_blank_text_field_setup`: References a text string made only of spaces, a long 88-instruction body.
- `configure_disk_and_dma_2`: Conditionally writes to the disk length, sync, DMA control, and interrupt request registers to configure disk drive operations and DMA channels.
- `control_disk_port_and_dma`: Writes the CIA B port B register together with the disk length and DMA control registers.
- `process_cia_port_data_2`: Reads and processes data from the CIAA port A register, performing bitwise operations and conditional checks on the input values.
- `update_port_a_button_state`: Uses the CIA A port A register that carries fire buttons and disk status.
- `forward_port_a_access_call`: A two-instruction routine that uses the CIA A port A register and calls one other routine.
- `update_cia_b_port_bits`: Uses the CIA B port B register and calls two other routines.
- `access_ciaa_register`: A two-instruction routine that accesses the CIAA port A data register.
- `access_ciab_register`: An eleven-instruction routine that accesses the CIAB port B data register and calls two other routines.
- `delegate_to_one_helper`: A seven-instruction routine that touches no hardware registers.
- `copy_data_blocks_2`: Copies multiple 128-byte blocks from source addresses defined in a table to a destination pointer, iterating through entries.
- `setup_boot_disk_and_blitter`: References the text SUP.boot and touches the blitter registers, bitplane pointer, disk pointer and length, interrupt and DMA registers, and the CIA A and CIA B port registers.
- `decode_huffman_data_3`: Initializes a buffer with zeros and then enters a loop to decode data.
- `run_short_leaf_routine`: A seven-instruction routine that calls nothing and touches no hardware registers or text.
