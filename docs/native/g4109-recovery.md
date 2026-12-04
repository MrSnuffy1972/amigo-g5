# Game 4109 (JumpNRoll v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04109). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (164250 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 204 of 204 named (0 author symbols), 204 of 204 described (115 by rule, 78 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1781 of 1781 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 176128 bytes, 52 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3966 of 3966 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 11913 |
| code | 8958 |
| data | 143373 |
| padding | 6 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Jnroll | 1 | 101 | 3 |
| game.slave | 1 | 317 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1742 | 99 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 63 | 34 |
| Jnroll#unpacked | 1 | 1743 | 52 |

## Cases handled

- JumpNRoll_v1.0/JumpNRoll_v1.0.hdf: hard-disk image (AmigaDOS OFS, 160 blocks): its filesystem parses and all 6 files in it are byte-identical to the extracted tree JumpNRoll_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1556 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- JumpNRoll_v1.0/JumpNRoll_v1.0_hdf/JumpNRoll/Jnroll: crunched executable unpacked with ancient scan (StoneCracker 4.04 Addr (xfd), 56688 -> 176128 bytes), 34 of 34 windows confirmed in reference RAM, loaded at an address: recovered as u4
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- JumpNRoll_v1.0/JumpNRoll_v1.0_hdf/JumpNRoll/Jnroll: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 176128 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Jnroll

- `initialize_and_process`: Initializes several registers and memory pointers, then processes data through multiple conditional branches and subroutine calls while updating counters and storing results in memory.
- `shift_and_accumulate`: Performs bitwise operations on word values from registers and memory locations, shifting and accumulating results in a loop structure that processes data from a pointer.
- `copy_byte_sequence`: Copies bytes between memory locations using decrementing counters and conditional branches, with a final comparison that may trigger a jump to another routine.

### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system_components`: Initializes system hardware components including DMA and interrupt settings, then enters an infinite loop that continuously calls multiple routines to handle game operations.
- `initialize_and_loop`: Initializes system components including DMA and interrupt settings, then enters an infinite loop that calls multiple routines and handles conditional execution based on a global variable.
- `frag_tst_bmi_jsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `process_input_char`: Handles a character input by checking if it's a backspace, and if so, clears the character at the current position in a buffer and adjusts counters accordingly.
- `read_cia_interrupt`: Reads from CIA hardware registers to process interrupt data, performs bit manipulation on the received byte, and updates global variables based on comparison results.
- `initialize_and_clear_interrupt`: Processes a lookup table index to load a value, stores it in memory, clears a specific bit in a hardware register, and sets a custom interrupt request.
- `spin_in_infinite_loop`: Reads the vertical-position hardware register and then enters an infinite loop, never returning to its caller.
- `initialize_buffer_data`: Initializes buffer data by calling functions with specific parameters, then processes character data using a lookup table to filter and copy alphanumeric characters.
- `filter_and_copy_characters`: Iterates through a source string and copies only alphanumeric characters to a destination buffer while skipping others, with a lookup table comparison for validation.
- `load_and_process_high_score_data`: Loads high score data from memory, calls a function to process it, and if successful, performs additional operations on the data before returning.
- `frag_moveq_not_move_eor_subq_bne_suba_r`: Short code fragment that loads 55 into d0, then inverts d0, then copies d0 to the stack, then exclusive-ors d0 into the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then copies the top of the stack to d0, then subtracts d0 from a1, then returns.
- `decode_bitstream`: Reads compressed data from a source buffer and writes decoded bytes to a destination buffer using bitwise operations and conditional branching based on bit values.
- `perform_bitwise_operations`: Executes bitwise operations on word values, performs conditional jumps based on comparison results, and manipulates register values through shifting and arithmetic operations.
- `copy_memory_data`: Copies data between memory locations using decrementing loops, compares addresses, and performs conditional branches based on comparison results.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `system_initialization`: Initializes system components including DMA and interrupt settings, then enters an infinite loop that continuously calls multiple routines to handle game operations similar to the main game loop.
- `setup_rendering_parameters`: Initializes rendering parameters by calculating memory addresses based on a counter, sets up several data structures with fixed values, and configures function pointers for later use.
- `handle_input_and_display`: Calls several initialization routines, checks a joystick button status, and sets up display parameters when the button is not pressed, otherwise returns immediately.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `update_object_pointers`: Updates object pointer chains by advancing through linked lists, calls initialization routines, clears a word-sized memory location, and sets up function pointers for different game operations.
- `frag_move_clr_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 300 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then returns.
- `initialize_game_data`: Sets up memory pointers for game objects by calculating addresses based on a counter value, clears several word-sized memory locations, and initializes multiple data structures with fixed values.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a3, then calls another routine, then copies an address to a fixed memory address, then copies 100 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_lea_bsr_cmpi_bne_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a3, then calls another routine, then loads the address of a fixed memory address into a0, then compares the memory at a0 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code.
- `update_frame_counter`: Increments a global frame counter and calls several other routines in sequence, likely for updating game state or rendering.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_lea_bsr_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a3, then calls another routine, then copies an address to a fixed memory address, then copies 100 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_lea_bsr_cmpi_bne_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a3, then calls another routine, then loads the address of a fixed memory address into a0, then compares the memory at a0 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_addi_rts`: Short code fragment that calls another routine, then adds 4 to a fixed memory address, then calls another routine, then returns.
- `setup_game_variables`: Initializes game variables by loading addresses, performing comparisons, and writing specific values to memory locations based on conditional checks.
- `frag_addi_move_clr_bra`: Short code fragment that adds 1 to a fixed memory address, then copies an address to a fixed memory address, then copies 100 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_subi_addi_bsr_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then adds 100 to a fixed memory address, then calls another routine, then returns.
- `frag_lea_bsr_move_clr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a3, then calls another routine, then copies an address to a fixed memory address, then copies 100 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine (3 times in a row), then copies an address to a fixed memory address, then returns.
- `frag_lea_bsr_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a3, then calls another routine, then clears a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_clr_rts_4`: Short code fragment that copies an address to a fixed memory address, then copies 300 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `decrement_and_update_positions`: Decrements specific values in memory locations and updates counters based on comparison results, potentially affecting game object positions or states.
- `increment_and_update_positions`: Increments specific values in memory locations and updates counters based on comparison results, potentially affecting game object positions or states.
- `frag_addi_move_cmp_bne_rts`: Short code fragment that adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_tst_beq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_bne_lea_cmpi_beq_subi_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then compares the memory at an offset from a0 with 48, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then copies 1 to a fixed memory address, then returns.
- `copy_and_process_data`: Copies data from a source location to a destination, processing pairs of bytes using a lookup table to populate specific offsets in the destination.
- `frag_bsr_add_movea_cmpa_bgt_subi_rts`: Short code fragment that calls another routine, then adds d1 to a fixed memory address, then copies a fixed memory address to a0, then compares a0 with a fixed memory address, then branches if the comparison was greater, then subtracts 4800 from a fixed memory address, then returns.
- `frag_bsr_add_movea_cmpa_bgt_subi_move_r`: Short code fragment that calls another routine, then adds d1 to a fixed memory address, then copies a fixed memory address to a0, then compares a0 with a fixed memory address, then branches if the comparison was greater, then subtracts 4800 from a fixed memory address, then copies an address to a fixed memory address, then returns.
- `update_counter`: Reads a long value from a fixed memory location, adds a byte from memory to it, stores the result back, then divides by five and clears the counter if the result is zero.
- `iterate_and_call`: Iterates through a table using nested loops, calling another routine with values from the table and adjusting memory pointers during each iteration.
- `select_table_entry`: Compares a word value at a memory address against four fixed constants, loads a table address based on the match, and copies a word from that table to the memory address.
- `frag_tst_bne_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `process_game_state`: Reads a value from memory, updates counters and memory locations based on that value, and writes calculated byte values to multiple memory addresses in a pattern.
- `frag_tst_beq_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_clr_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `clear_global_state_flags`: Clears two 16-bit global variables to zero and stores the constant address of a table into a third global variable, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_clr_rts_3`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then returns.
- `clear_global_state_flags_2`: Clears two 16-bit global variables to zero and stores the constant address of a table into a third global variable, then returns.
- `clear_global_state_flags_3`: Clears two 16-bit global variables to zero and stores the constant address of a table into a third global variable, then returns.
- `format_number`: Converts a long value into a six-digit decimal string representation, stores it in memory, and copies the result to another memory location using a loop.
- `frag_lea_move_cmpi_bne_tst_beq_subi_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 3 to d7, then compares an indexed entry from a0 with 48, then branches if the last result was not zero, then copies 57 to an indexed entry from a0, then tests d7, then branches if the last result was zero, then subtracts 1 from d7, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (4 times in a row), then returns.
- `update_animation`: Calculates an address based on a value in memory, updates that memory location with the calculated address, calls another routine, and adjusts a counter with wraparound logic.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was zero, then compares a fixed memory address with an address, then branches if the last result was zero, then copies 1 to d0, then returns.
- `configure_blitter`: Sets up blitter registers for multiple operations by loading source and destination addresses, configuring control words, and executing blitter commands in a loop.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 1986 to a fixed memory address, then returns.
- `frag_lea_clr_cmp_ble_addi_bra`: Short code fragment that loads the address of a fixed memory address into a0, then clears d7, then compares d0 with an indexed entry from a0, then branches if the comparison was less or equal, then adds 1 to d7, then jumps to another point in the code.
- `frag_bsr_move_rts_4`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then copies a1 to a fixed memory address, then copies 2 to a fixed memory address (2 times in a row), then copies 1025 to a fixed memory address, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_bsr_move_clr_rts_2`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 1026 to a fixed memory address, then returns.
- `frag_lea_bsr_move_clr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 21588 to a fixed memory address, then returns.
- `process_data_stream`: Reads through a data stream until it finds a termination marker, skips over special entries marked with a specific value, and calls another routine for each valid entry.
- `frag_move_adda_dbra_suba_rts`: Short code fragment that copies 7 to d7, then copies the memory at a1 (advancing a1) to the memory at a2, then adds 40 to a2, then loops back while counting down d7, then subtracts 319 from a2, then returns.
- `set_flag`: Decrements a counter and when it reaches zero, reads from a table, calculates an address, and sets a specific bit in memory at that address.
- `clear_flag`: Decrements a counter and when it reaches zero, reads from a table, calculates an address, and clears a specific bit in memory at that address.
- `update_game_state`: Updates game state by decrementing a counter, processing byte values from memory, and calling functions based on conditional checks and loop iterations.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 7 to d7, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 42 to a1, then loops back while counting down d7, then returns.
- `setup_blitter_dma`: Configures multiple blitter registers including source and destination pointers, modulo values, and transfer size while setting up a specific bit mask pattern in the blitter control registers.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `clear_memory_blocks`: Clears memory blocks at three different addresses by writing zero bytes to each location in a loop, using different loop counters for each block.
- `initialize_level_data`: Writes a series of 32-bit values to memory starting at address in a0, with some values loaded from global tables and others computed from loop counters.
- `frag_move_addi_swap_rts`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then adds 2 to d0, then swaps the halves of d1, then copies d1 to the memory at a0 (advancing a0), then copies d0 to the memory at a0 (advancing a0), then adds 2 to d0, then swaps the halves of d1, then copies d1 to the memory at a0 (advancing a0), then returns.
- `frag_bsr_move_rts_6`: Short code fragment that calls frag_lea_bsr_move_clr_rts_4, then calls frag_lea_bsr_rts, then calls frag_lea_bsr_rts_2, then copies an address to a fixed memory address, then calls initialize_sprite_data, then copies an address to a fixed memory address, then returns.
- `frag_bsr_move_rts_7`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 9 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_bsr_subi_cmpi_beq_rts_move`: Short code fragment that calls another routine, then subtracts 1 from a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then returns, then copies an address to a fixed memory address, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 8 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_bsr_subi_cmpi_beq_rts_move_2`: Short code fragment that calls another routine, then subtracts 1 from a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then returns, then copies an address to a fixed memory address, then returns.
- `frag_bsr_clr_move_rts`: Short code fragment that calls decrement_and_update_positions, then clears a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_bsr_move_rts_8`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then returns.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_bsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_clr_rts_5`: Short code fragment that copies an address to a fixed memory address, then copies 100 to a fixed memory address, then clears a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `initialize_structure`: Initializes fields of a data structure starting at address in a6, sets up counters and calculates position values based on input parameters.
- `handle_joystick_input`: Processes joystick input from port 1 to update character position and state, including boundary checks and character value clamping.
- `frag_movea_move_bsr_addi_rts`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a0, then copies 15 to d5, then calls copy_character_data, then adds 640 to a fixed memory address, then adds 20 to a fixed memory address, then returns.
- `frag_movea_move_bsr_lea_addi_rts`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a3, then copies the memory at a3 to d5, then calls copy_character_data, then copies 5 to d5, then loads the address of a fixed memory address into a0, then calls another routine, then adds 640 to a fixed memory address, then adds 20 to a fixed memory address, then returns.
- `update_data_table`: Updates a data table by writing values and performing sorting operations, then sets up a pointer to the next available slot.
- `sort_data_blocks`: Performs sorting operations on data blocks using a complex nested loop structure with multiple memory copy operations.
- `copy_character_data`: Reads a byte from a buffer, uses it as an index to access a table, copies 8 bytes from the table to a destination buffer, and repeats this process a specified number of times.
- `format_number_string_2`: Converts a 32-bit number into a formatted string representation with decimal digits stored in specific memory locations.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 2 to d7, then copies a fixed memory address to d4, then copies a fixed memory address to d1, then calls another routine, then returns.
- `pack_pixel_data`: Combines several input values through arithmetic and bit manipulation operations to produce two 16-bit values that are stored at two different memory locations.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_dbra_adda_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 23999 to d6, then copies 3 to d7, then copies the memory at a0 to the memory at a1 (advancing a1), then loops back while counting down d7, then adds 2 to a0, then loops back while counting down d6, then returns.
- `disable_audio_playback`: Clears the audio playing flag and zeroes four audio channel period registers.
- `initialize_sprite_data`: Initializes sprite data structures by copying values from tables, performing arithmetic operations, and setting up hardware registers for DMA and audio processing.
- `update_audio_channels`: Updates four audio channel parameters by decrementing counters and reading values from a table into memory.
- `update_sprite_data`: Loads sprite attributes from a table based on a counter value, updates position and animation state, and configures DMA for sprite rendering.
- `parse_command_stream`: Reads a byte stream to update internal state, manipulate a global bitmask, and control pointers based on encoded commands.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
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
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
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

### Jnroll#unpacked

- `main_game_loop`: Initializes system hardware registers including DMA and interrupt settings, then enters an infinite loop that continuously calls multiple routines to handle game updates and rendering.
- `check_joystick_input`: Tests joystick input state and updates multiple global variables based on button states and movement direction.
- `update_timer_value`: Decrements a memory location value and sets a timer flag when conditions are met, otherwise returns immediately.
- `copy_sprite_data`: Copies sprite coordinate data from one memory location to another using indexed addressing with loop counter.
- `frag_bsr_add_movea_cmpa_bgt_subi_rts_2`: Short code fragment that calls another routine, then adds d1 to a fixed memory address, then copies a fixed memory address to a0, then compares a0 with a fixed memory address, then branches if the comparison was greater, then subtracts 4800 from a fixed memory address, then returns.
- `frag_bsr_add_movea_cmpa_bgt_subi_move_r_2`: Short code fragment that calls another routine, then adds d1 to a fixed memory address, then copies a fixed memory address to a0, then compares a0 with a fixed memory address, then branches if the comparison was greater, then subtracts 4800 from a fixed memory address, then copies an address to a fixed memory address, then returns.
- `calculate_average`: Adds a byte value to a global variable, performs division by five, and clears the global variable if result is zero.
- `process_table_entries`: Iterates through a table of word values, processes each entry with another routine, and updates memory addresses in a loop with different offsets.
- `write_mapped_value`: Compares input word with predefined constants and writes mapped values from tables based on matching conditions.
- `update_counter_and_table`: Updates a counter and processes values from a table when the counter is non-zero and the table entry equals -1.
- `initialize_sequence_data`: Initializes multiple global variables with predefined values and calls other routines to set up sequence data.
- `execute_sequence_action`: Compares input data with stored values, calculates an index, and executes a function pointer from a table based on that index.
- `format_number_string`: Converts a large number into a formatted string representation with leading zeros and copies it to a buffer.
- `frag_lea_move_cmpi_bne_tst_beq_subi_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 3 to d7, then compares an indexed entry from a0 with 48, then branches if the last result was not zero, then copies 57 to an indexed entry from a0, then tests d7, then branches if the last result was zero, then subtracts 1 from d7, then jumps to another point in the code, then subtracts 1 from an indexed entry from a0.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (4 times in a row), then returns.
- `update_screen_offset`: Calculates screen memory address using multiplication and addition, calls another routine, then updates a counter with overflow handling.
- `frag_cmpi_beq_move_rts_2`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was zero, then compares a fixed memory address with an address, then branches if the last result was zero, then copies 1 to d0, then returns, then copies 2 to d0, then returns, then copies 3 to d0, then returns.
- `configure_blitter_2`: Sets up blitter registers for a graphics operation using predefined memory addresses and values, then performs multiple iterations of this setup with incrementing pointers.
- `process_data_blocks`: Calls another routine multiple times with different memory addresses loaded into register a0, processing data blocks sequentially.
- `frag_bsr_move_clr_rts_3`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 1986 to a fixed memory address, then returns.
- `scan_and_process_bytes`: Scans through a byte array until finding a specific value, then performs calculations and calls another routine with computed addresses.
- `frag_bsr_move_rts_5`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then copies a1 to a fixed memory address, then copies 2 to a fixed memory address (2 times in a row), then copies 1025 to a fixed memory address, then returns.
- `frag_lea_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_bsr_move_clr_rts_4`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 1026 to a fixed memory address, then returns.
- `frag_lea_bsr_move_clr_rts_5`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then copies an address to a fixed memory address, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 21588 to a fixed memory address, then returns.
- `parse_data_stream`: Parses a data stream, skipping certain values and calling another routine for processing, continuing until end marker is found.
- `frag_move_adda_dbra_suba_rts_2`: Short code fragment that copies 7 to d7, then copies the memory at a1 (advancing a1) to the memory at a2, then adds 40 to a2, then loops back while counting down d7, then subtracts 319 from a2, then returns.
- `set_bit_flag`: Checks a counter and sets a specific bit in memory when the counter reaches zero, then decrements the counter otherwise.
- `clear_bit_flag`: Checks a counter and clears a specific bit in memory when the counter reaches zero, then decrements the counter otherwise.
- `update_global_var`: Decrements a global variable and performs bit manipulation on byte values from a table, updating another global variable based on conditions.
- `frag_lea_move_adda_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 7 to d7, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then adds 42 to a1, then loops back while counting down d7, then returns.
- `initialize_blitter_params`: Configures blitter registers for a graphics operation with specific memory addresses and parameters, then returns immediately.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `clear_memory_blocks_2`: Clears multiple memory blocks of different sizes by setting each byte to zero in a loop, using precomputed address and count values.
- `initialize_level_data_2`: Populates a memory buffer with structured data elements including coordinates, flags, and parameters for game objects.
- `frag_move_addi_swap_rts_2`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then adds 2 to d0, then swaps the halves of d1, then copies d1 to the memory at a0 (advancing a0), then copies d0 to the memory at a0 (advancing a0), then adds 2 to d0, then swaps the halves of d1, then copies d1 to the memory at a0 (advancing a0), then returns.
- `initialize_cursor_and_compute_display`: Loads a global pointer into a6, stores it into two boundary globals, adds 15 to the upper bound, then computes a horizontal offset by subtracting a base address from the pointer, dividing by 20, multiplying by 16, and adding 38.
- `process_joystick_input_and_update_cursor`: Reads the JOY1DAT hardware register every fourth call via a counter.
- `frag_movea_move_bsr_addi_rts_2`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a0, then copies 15 to d5, then calls another routine, then adds 640 to a fixed memory address, then adds 20 to a fixed memory address, then returns.
- `frag_movea_move_bsr_lea_addi_rts_2`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to a3, then copies the memory at a3 to d5, then calls another routine, then copies 5 to d5, then loads the address of a fixed memory address into a0, then calls another routine, then adds 640 to a fixed memory address, then adds 20 to a fixed memory address, then returns.
- `initialize_row_entry_and_find_empty_slot`: Compares a global value against a table head, and if greater, writes it into the first record followed by a sentinel of negative one and fourteen space characters.
- `sort_adjacent_rows_in_table`: Uses nested loops to compare 32-bit values at entries spaced 20 bytes apart across a 9-by-8 grid of records.
- `copy_character_glyphs_to_screen_buffer`: Reads a byte from a0, subtracts 32, multiplies by 8 to index into a font table, then copies 7 bytes per row for 7 rows into the destination pointed to by a2.
- `convert_number_to_bcd_digits`: Extracts individual decimal digits from a 16-bit value in d5 by repeated division by 10000, 1000, 100, and 10.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 2 to d7, then copies a fixed memory address to d4, then copies a fixed memory address to d1, then calls another routine, then returns.
- `pack_coordinates_into_word_pair`: Adds 48 to a value in d1, combines it with values from d4 and d7 using shifts and OR operations, and stores the resulting packed 16-bit words to the addresses pointed to by a0 and a1.
- `frag_lea_move_dbra_adda_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 23999 to d6, then copies 3 to d7, then copies the memory at a0 to the memory at a1 (advancing a1), then loops back while counting down d7, then adds 2 to a0, then loops back while counting down d6, then returns.
- `initialize_sprite_data_2`: Initializes sprite data structures by copying values from tables, performing arithmetic operations, and setting up hardware registers for DMA and interrupt handling.
- `update_audio_channels_2`: Updates four audio channel parameters by decrementing counters and reading values from a table into memory.
- `update_sprite_data_2`: Loads sprite attributes from a table using offset values, updates sprite position and state variables, and configures DMA settings for video display.
- `parse_command_stream_2`: Reads a byte stream to update internal state, manipulate a global bitmask, and control pointers based on encoded commands.
