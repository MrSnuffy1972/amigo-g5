# Game 2572 (1000 miglia (1991)(simulmondo)(en-it)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02572). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (936336 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 41 raw-word lines |
| Functions named and described | pass, 216 of 216 named (0 author symbols), 216 of 216 described (77 by rule, 129 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2544 of 2544 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5496 of 5496 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 42641 |
| code | 23570 |
| data | 862239 |
| padding | 206 |
| unused | 7680 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| 1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf:bootblock | 1 | 121 | 11 |
| logged disk load from 1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3772 | 131 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1598 | 73 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |

## Cases handled

- 1000 miglia (1991)(simulmondo)(en-it)[cr csl]/1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf: custom-format (non-DOS) disk, 1743 non-empty blocks: matched against track-loaded segments
- 1000 miglia (1991)(simulmondo)(en-it)[cr csl]/1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf: the boot block reads 37376 bytes from disk offset 805888 to an address (found statically); recovered as a unit
- runtime segment an address: 2123 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 421 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1000 miglia (1991)(simulmondo)(en-it)[cr csl]/1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf: 1 logged loads cover 37376 bytes of the image
- 1000 miglia (1991)(simulmondo)(en-it)[cr csl]/1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf: blocks 1647-1677 (bytes 843264-859136) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.23)
- 1000 miglia (1991)(simulmondo)(en-it)[cr csl]/1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf: blocks 1680-1681 (bytes 860160-861184) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.49)
- 1000 miglia (1991)(simulmondo)(en-it)[cr csl]/1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf: blocks 1688-1720 (bytes 864256-881152) outside the filesystem hold data, not code (opcode density 0.028, entropy 4.83)
- 1000 miglia (1991)(simulmondo)(en-it)[cr csl]/1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf: blocks 1728-1759 (bytes 884736-901120) outside the filesystem hold data, not code (opcode density 0.003, entropy 3.90)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 32 bytes, added as run-time units
- 1 packed track region(s), 804864 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### 1000 Miglia (1991)(Simulmondo)(En-It)[cr CSL].adf:bootblock

- `initialize_dma_and_interrupts`: Initializes DMA and interrupt settings by configuring hardware registers, sets up memory locations with specific values, and performs a loop to copy data from a table to a target address.
- `process_input_data`: Processes input data by decrementing a counter, moving bytes from one location to another, and updating memory addresses.
- `frag_lsr_beq_rts`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_beq_roxl_dbra_rts`: Short code fragment that loads 0 into d1, then shifts d5 right by d4, then branches if the last result was zero, then rotates d1 left through the extend flag by d4, then loops back while counting down d0, then returns.
- `frag_move_roxr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then jumps to another point in the code.
- `process_input_loop_2`: Processes input data by decrementing a counter, moving bytes from one location to another, and updating memory addresses.
- `process_input_loop`: Contains a loop that processes input data by decrementing a counter, moving bytes from one location to another, and updating memory addresses based on the loop counter.
- `frag_lea_move_jmp`: Short code fragment that loads the address of a fixed memory address into a7, then copies 34384 to a fixed memory address, then copies 431 to a fixed memory address, then jumps to another point in the code.
- `frag_move_jsr_movem_rts`: Short code fragment that copies 2048 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 2 to the memory at an offset from a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_joystick_input_2`: Reads joystick input from hardware registers, performs bitwise manipulations to combine the values, and stores the result in a global variable.
- `process_input_and_configure`: Reads input state from global variables and hardware registers, updates joystick coordinates, configures coprocessor and blitter settings, and manages game state transitions based on input conditions.
- `frag_bsr_lea_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine (3 times in a row), then returns.
- `frag_bsr_lea_rts_2`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine (3 times in a row), then returns.
- `configure_coprocessor_and_blitter`: Configures coprocessor registers with specific addresses and values, sets up blitter parameters for graphics operations, and manages multiple data block processing routines based on conditional flags.
- `frag_lea_move_asl_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d6, then shifts d6 left by 2, then copies an indexed entry from a0 to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `store_and_configure`: Stores a byte value from a register into a memory location pointed to by another register, then performs a series of bitwise OR operations on the same register with various constant values before calling multiple routines and returning.
- `frag_cmpi_bge_addi_rts`: Short code fragment that compares a fixed memory address with 64, then branches if the comparison was greater or equal, then adds 4 to a fixed memory address, then returns.
- `frag_tst_ble_subi_rts`: Short code fragment that tests a fixed memory address, then branches if the comparison was less or equal, then subtracts 4 from a fixed memory address, then returns.
- `frag_tst_ble_move_bsr_subi_bra_rts`: Short code fragment that tests a fixed memory address, then branches if the comparison was less or equal, then copies d0 to the stack, then copies 3 to d0, then calls another routine, then copies the top of the stack to d0, then subtracts 1 from a fixed memory address, then jumps to another point in the code, then returns.
- `read_joystick_status`: Reads the joystick status from a hardware register, checks a specific bit and returns immediately without further processing.
- `frag_bsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `frag_move_jsr_bsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 0 to a fixed memory address, then copies 64 to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_jsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `configure_coprocessor_blocks`: Configures coprocessor settings by setting memory addresses in hardware registers, performs multiple loops with different parameters, calls several subroutines, and updates global variables before returning.
- `frag_move_bset_subi_btst_beq_dbra_bclr`: Short code fragment that copies 16 to a fixed memory address, then copies 100 to a fixed memory address, then copies 25 to a fixed memory address, then sets bit 0 of a fixed memory address, then subtracts 1 from d0, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then clears bit 0 of a fixed memory address, then returns.
- `manage_animation_sequence`: Controls animation frame progression by checking a global flag, updating counters, and calling graphics routines to configure blitter parameters for rendering.
- `setup_graphics_parameters_4`: Configures graphics-related parameters including blitter settings and display list pointers, then initializes multiple hardware registers and performs a series of operations involving memory copying and bit manipulation.
- `setup_coprocessor_and_blitter`: Configures coprocessor registers with specific values, initializes blitter parameters through multiple subroutine calls, and performs a loop of blitter setup operations before returning.
- `execute_graphics_operations`: Enables DMA channels and calls multiple graphics routines to configure blitter registers and perform bit block transfer operations based on a flag test.
- `update_speed_values`: Updates speed-related values in a global variable based on bit tests and arithmetic operations, with conditional addition or subtraction of calculated deltas.
- `calculate_position_offsets`: Calculates position offsets using bitwise operations and multiplication, storing results in multiple global variables for coordinate calculations.
- `pack_coordinates`: Packs coordinate data from two words into a single long word with bit manipulation, then stores the result in multiple memory locations with incremental offsets.
- `setup_blitter_parameters`: Sets up blitter parameters for graphics rendering by calculating addresses and configuring hardware registers with specific values based on a global variable.
- `configure_blitter_registers`: Configures multiple blitter hardware registers for graphics operations, setting up source and destination pointers along with size and mode parameters.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_bsr_lea_rts_3`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine (5 times in a row), then returns.
- `clear_global_bit`: Clears bit 0 of a global variable, calls another routine multiple times, updates the global variable with a value from a table, and then clears the global variable.
- `convert_ascii_to_uppercase`: Processes a character from a buffer, converts lowercase letters to uppercase, and updates the buffer pointer.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_input_buffer`: Initializes a buffer with spaces, reads keyboard input, handles backspace and character insertion, and updates a global counter and buffer contents based on input.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_movem_asr_subq_move_dbra_rts`: Short code fragment that saves registers on the stack, then shifts d0 right by 2, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_tst_beq_mulu_move_dbra_bsr_rts`: Short code fragment that tests d5, then branches if the last result was zero, then multiplies d5 by 4096 (unsigned), then copies d5 to d4, then loops back while counting down d4, then calls another routine (2 times in a row), then loops back while counting down d6, then returns.
- `update_color_values`: Iterates through two lists of words, compares their nibbles, and updates the destination list with modified values based on the comparison results.
- `frag_bsr_subi_bne_rts`: Short code fragment that calls another routine, then subtracts an address from d1, then branches if the last result was not zero, then returns.
- `frag_lea_adda_move_clr_eor_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds an address to a0, then copies 513 to d7, then clears d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d1, then loops back while counting down d7, then returns.
- `process_keyboard_input`: Reads a byte from the keyboard serial register, clears that register, stores the byte in a global variable, and updates a global word based on whether the byte matches specific characters.
- `read_joystick_input`: Reads joystick input from hardware registers, performs bitwise manipulations to combine the values, and stores the result in a global variable.
- `initialize_io_components`: Initializes IO system components by setting up global variables with device information, performing arithmetic operations on memory values, and calling an initialization routine.
- `initialize_io_operations`: Initializes device IO operations by setting up ports, opening devices, checking bit states, and performing multiple IO operations with different parameters.
- `initialize_io_system`: Initializes the IO system by setting up ports, opening devices, performing IO operations, and managing port removal and device closing with error handling.
- `setup_device_io_operations`: Sets up device IO operations by initializing ports, opening devices, checking bit states, and performing multiple IO operations with different parameters.
- `process_data_blocks`: Processes data blocks based on specific magic numbers and updates pointers, then calls multiple subroutines to handle different block types before returning.
- `frag_movem_lea_subi_move_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of an indexed entry from a0 into a0, then loads the address of an indexed entry from a3 into a3, then subtracts 1 from d0, then copies the memory just below a0 (moving a0 down) to the memory just below a3 (moving a3 down), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `compare_memory_values`: Compares a global variable against values in a memory table until a match is found or the end marker is reached, then returns immediately.
- `decrypt_data_block`: Calculates a value based on a sequence of bytes from a table, and if this value matches a word at an offset from a pointer, performs an XOR operation on a block of longwords.
- `bit_shift_and_rotate_2`: Performs bitwise operations including right shifts, rotates, and logical operations on data in registers and memory locations.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `bit_shift_and_rotate`: Performs bitwise operations including right shifts, rotates, and logical operations on data in registers and memory locations, processing data in a loop until a counter reaches zero.
- `fill_aligned_memory`: Aligns two pointers to 32-byte boundaries and then copies a block of eight longwords from a global table to the destination address in a loop.
- `frag_bsr_cmpi_bra_rts`: Short code fragment that calls another routine, then compares d1 with an address, then jumps to another point in the code, then returns.
- `frag_lea_adda_move_clr_ror_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds an address to a0, then copies 2278 to d7, then clears d1, then copies the memory just below a0 (moving a0 down) to d2, then rotates d1 right by d2, then adds d2 to d1, then loops back while counting down d7, then returns.
- `frag_movem_move_adda_dbra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 to the memory at a1, then adds d0 to a0, then adds d1 to a1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `setup_blitter_parameters_2`: Configures blitter registers for graphics operations using calculated parameters from input values, and sets up memory offsets for bit block transfers.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `calculate_structure_fields`: Calculates several values based on register contents and a structure, then stores the results into specific offsets of that structure using arithmetic operations and bit manipulation.
- `frag_moveq_exg_bra`: Short code fragment that loads 1 into d7, then exchanges d0 and d1, then jumps to another point in the code.
- `frag_neg_cmp_bge_moveq_bra`: Short code fragment that negates d1, then compares d1 with d0, then branches if the comparison was greater or equal, then loads 25 into d7, then jumps to another point in the code.
- `frag_moveq_exg_bra_2`: Short code fragment that loads 5 into d7, then exchanges d0 and d1, then jumps to another point in the code.
- `frag_neg_tst_blt_cmp_bge_moveq_bra`: Short code fragment that negates d0, then tests d1, then branches if the comparison was less, then compares d1 with d0, then branches if the comparison was greater or equal, then loads 21 into d7, then jumps to another point in the code.
- `frag_moveq_exg_bra_3`: Short code fragment that loads 9 into d7, then exchanges d0 and d1, then jumps to another point in the code.
- `frag_neg_cmp_bge_moveq_bra_2`: Short code fragment that negates d1, then compares d1 with d0, then branches if the comparison was greater or equal, then loads 29 into d7, then jumps to another point in the code.
- `update_structure_fields`: Calculates several values based on registers and a structure in a6, then stores them into offsets 50, 52, 58, 64, 72, 84, 98, and 100 of that structure.
- `apply_bit_rotated_mask_to_buffer`: Calculates a starting offset using multiplication and bit shifts, then enters a loop that performs a bitwise rotation on a byte and applies it to a memory buffer via a pointer in a1.
- `update_joystick_coordinates`: Reads joystick movement data from hardware registers, updates coordinate values in memory, performs boundary checks on the coordinates, and calls another routine to handle the updated values.
- `pack_coordinates_2`: Combines input values with constants, performs bit operations on the results, and stores the packed data into a memory location pointed by a1.
- `increment_counter`: Updates a counter value based on conditions from memory, and resets it to zero when certain criteria are met.
- `setup_blitter_parameters_3_2`: Configures blitter registers for graphics operations using calculated parameters from input values.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `setup_blitter_parameters_3`: Configures blitter registers for graphics operations using calculated parameters from input values, sets up memory offsets for bit block transfers, and updates a counter value in memory.
- `frag_clr_cmp_beq_addi_tst_bra_rts`: Short code fragment that clears d1, then compares d0 with an indexed entry from a6, then branches if the last result was zero, then adds 1 to d1, then tests an indexed entry from a6, then branches if the last result was zero, then jumps to another point in the code, then returns.
- `compare_coordinates`: Compares coordinate values against data in memory using multiple conditional checks, advancing through a linked list until a match is found or the end is reached.
- `compare_coordinates_2`: Compares coordinate values against data in memory using multiple conditional checks.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a3, then jumps to another point in the code.
- `load_and_process_coordinates`: Loads coordinate pairs from a memory location, performs subtraction on them, and prepares parameters for a graphics operation by setting up multiple register values and calling another routine.
- `setup_graphics_parameters_1`: Initializes graphics parameter values for blitter operations using predefined constants, sets up memory addresses for source and destination buffers, and calls a routine to configure blitter registers.
- `setup_graphics_parameters_2`: Initializes graphics parameter values for blitter operations with specific register settings, configures memory addresses for source and destination buffers, and invokes a routine to set up blitter parameters.
- `setup_graphics_parameters_3`: Configures graphics operation parameters using fixed constants, sets up memory locations for source and destination data, and calls a routine to perform blitter register setup.
- `update_race_data_2`: Updates race-related data based on joystick input, clears and initializes global variables, and copies structured data from a table to another location.
- `clear_and_setup_blitter`: Clears two global variables, sets a bit in a status variable, configures blitter parameters twice by calling another routine with specific values, and then clears the same bit in the status variable.
- `clear_bit_and_copy`: Clears a bit in a global variable, then performs two blitter operations by calling another routine with specific parameters, and finally sets the same bit in the global variable.
- `configure_blitter_registers_2`: Sets up multiple blitter-related global variables with specific values and configures blitter parameters using calculated memory offsets.
- `configure_blitter_and_execute`: Sets up blitter parameters for graphics operations, executes data transfer routines, and manages register states during the process.
- `initialize_coprocessor`: Sets up coprocessor registers with specific values and calls other routines to configure hardware parameters for display or graphics processing.
- `configure_coprocessor`: Configures coprocessor settings by calling multiple routines with different parameters, then updates hardware registers with specific addresses and clears a flag.
- `clear_and_setup_globals`: Clears multiple global variables and sets specific bits in status registers, then initializes a memory block with fixed values before returning.
- `frag_bsr_rts_bclr_bra_bset`: Short code fragment that calls another routine (2 times in a row), then returns, then clears bit 1 of a fixed memory address, then jumps to another point in the code, then sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_move_subq`: Short code fragment that loads the address of a fixed memory address into a0, then copies d7 to d6, then subtracts 4 from d6, then copies d6 to a fixed memory address.
- `load_and_process_coordinates_2`: Loads coordinate values from memory, performs arithmetic operations on them, and calls another routine to pack the processed coordinates into a memory location.
- `configure_blitter_parameters`: Sets up blitter registers for graphics operations using calculated parameters from input values, and sets up memory offsets for bit block.
- `setup_display_operations`: Initializes various display parameters including global variables, performs multiple graphics operations by calling different routines with specific parameters, and handles conditional execution based on a flag value.
- `frag_lea_move_mulu_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then multiplies d0 by 5 (unsigned), then loads the address of an indexed entry from a0 into a0, then calls another routine, then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `update_graphics_coordinates`: Updates graphics coordinates by iterating through data structures, performing calculations on values, and calling blitter setup routines for each coordinate pair.
- `update_graphics_index`: Calculates an index from input data, updates a global variable with a value from a table, and calls another routine twice while managing register contents and memory locations.
- `copy_graphics_data`: Copies graphics parameter data from a source table to a destination buffer, using calculated offsets and multiple blitter configuration calls.
- `frag_move_subi_blt_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts 1 from d0, then branches if the comparison was less, then copies d0 to a fixed memory address, then returns.
- `frag_move_addq_cmpi_bgt_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with 5, then branches if the comparison was greater, then copies d0 to a fixed memory address, then returns.
- `process_input_event`: Reads a joystick status byte, adjusts it using bitwise operations, and dispatches to different handlers based on the adjusted value.
- `frag_tst_ble_move_bsr_subi_bra_rts_2`: A fragment routine that performs conditional checks, moves data, calls subroutines, subtracts values, and branches or returns.
- `dispatch_graphics_commands`: Initializes display parameters, processes input commands through conditional branches, and dispatches to various graphics routines based on input values while managing global variables and calling multiple subroutines.
- `handle_text_input`: Processes keyboard input for text editing, handles backspace operations, inserts characters into a buffer, and updates display graphics using blitter operations.
- `scan_string`: Scans through a string structure looking for a matching character while checking for null terminators, advancing the pointer by three bytes each iteration.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a4, then copies an address to d6, then jumps to another point in the code.
- `update_collision_data`: Processes joystick input status and updates collision detection values based on calculated differences between joystick coordinates and other data.
- `process_joystick_input`: Handles joystick input processing by checking specific button states, updating coordinate values in memory locations, and calling graphics routines when certain conditions are met while managing register contents.
- `frag_move_ext_mulu_divu_rts`: Short code fragment that copies the memory at a6 to d6, then sign-extends d6, then multiplies d6 by 150 (unsigned), then divides d6 by 180 (unsigned), then copies d6 to the memory at a6, then returns.
- `frag_move_ext_mulu_divu_rts_2`: Short code fragment that copies the memory at a6 to d6, then sign-extends d6, then multiplies d6 by 180 (unsigned), then divides d6 by 150 (unsigned), then copies d6 to the memory at a6, then returns.
- `configure_graphics_operation`: Sets up graphics parameters for blitter operations by loading specific addresses into registers, configuring operation parameters, and calling a graphics routine with predefined values.
- `initialize_graphics_settings`: Initializes multiple global variables with fixed values, calls a graphics routine twice, and manages register contents before returning to the caller.
- `frag_bsr_rts_bclr_bra_bset_2`: A fragment routine that calls a subroutine, returns, clears a bit, branches, and sets a bit.
- `frag_move_tst_blt_cmp_beq_moveq_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then tests d0, then branches if the comparison was less, then copies a fixed memory address to d1, then compares d1 with d0, then branches if the last result was zero, then copies d0 to a fixed memory address, then loads 1 into d7, then calls another routine, then returns.
- `toggle_and_setup_graphics`: Sets a bit in a global variable, configures graphics parameters for blitter operations using calculated values, and clears the same bit before returning.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then loads 0 into d7, then calls another routine, then returns.
- `process_graphics_data_and_update_flags`: Processes graphics data using calculated memory addresses, updates multiple registers with values from a table, and manages blitter operations while setting and clearing flags.
- `set_flag_and_wait`: Sets a global flag to one, calls several routines, clears the flag and resets a counter to zero, then calls more routines before returning.
- `load_multiple_values`: Repeatedly loads values from memory pointed by a0 into register d0, performing a total of twenty-one such operations before finally moving the value in d0 to itself.
- `set_graphics_flags`: Sets a specific bit in a global variable, calls multiple routines, clears the same bit, resets another global variable to zero, and then calls additional routines before returning.
- `check_joystick_input`: Reads joystick status from a hardware register, checks a specific bit and returns immediately without further processing.
- `loop_and_accumulate`: Executes a loop of seven iterations calling another routine each time, then adds a constant value to a global variable.
- `update_render_state`: Updates a global variable based on comparisons of values from memory locations, then performs bit manipulation on another global variable before calling a routine and clearing a bit.
- `adjust_and_process`: Reads a global variable, conditionally adjusts its value based on arithmetic operations, and processes a loop until the adjusted value reaches zero.
- `update_race_state`: Updates race-related state variables and performs graphics operations based on game logic, including incrementing or decrementing counters and managing bit flags in global memory locations.
- `setup_graphics_coordinates`: Calculates graphics coordinates by scaling a value from a table and then calls the blitter setup routine with predefined parameters.
- `format_and_display_numbers`: Formats numeric values by converting them to ASCII characters, accumulates digit sums, and calls graphics rendering routines to display formatted numbers on screen.
- `frag_btst_beq_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_game_state`: Updates a global variable based on input conditions and performs conditional operations including incrementing or decrementing the variable, with checks against specific values and calls to other routines.
- `update_race_display`: Sets a global flag, calls rendering routines multiple times, and clears a specific global variable before returning.
- `update_race_data`: Checks a global flag bit and performs data shifting operations on a table of structured entries when the bit is set, then copies data from a source structure to the first entry in the table.
- `render_race_display`: Sets a global flag, calls another routine multiple times, and iterates through a table of entries to call routines with specific data values while updating character display values.
- `frag_movem_moveq_bsr_lea_rts`: Short code fragment that saves registers on the stack, then loads 10 into d1, then loads 6 into d7, then calls another routine (2 times in a row), then loads the address of a fixed memory address into a1, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `convert_number_to_string`: Converts a long integer division result into a string representation by repeatedly dividing by a divisor and storing remainder digits in reverse order.
- `frag_movem_lea_move_subi_cmpi_bne_bsr_d`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies d7 to d5, then subtracts 2 from d7, then compares the memory at a0 with 48, then branches if the last result was not zero, then calls another routine, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_subi_lea_dbra_rts`: Short code fragment that copies d5 to d6, then subtracts 1 from d6, then loads the address of a location in the code into a1, then copies the memory at an offset from a1 to the memory at a1 (advancing a1), then loops back while counting down d6, then returns.
- `frag_move_asl_asr_rts`: Short code fragment that copies 16 to a fixed memory address, then copies a location in the code to d0, then shifts d0 left by 4, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then returns.
- `frag_bset_rts`: Short code fragment that sets bit 0 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then returns.
- `handle_interrupt_flags`: Checks interrupt flags in hardware registers and branches based on the status.
- `increment_bcd_digits`: Performs carry propagation on a 4-byte BCD value by checking each digit's high nibble, incrementing the appropriate byte when exceeding decimal 9, and handling multiple digit positions.
- `process_pixel_data`: Processes pixel data by extracting nibbles from a source value, calling helper routines with different parameters, and then calling another routine with a constant value.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a2, then copies an indexed entry from a2 to d1, then returns.
- `copy_pixel_rows`: Copies 8 bytes from a source buffer to a destination buffer at calculated offsets based on input parameters.
- `initialize_rendering_parameters_2`: Initializes multiple rendering parameter sets by calling a library routine with identical source addresses but different destination parameters.
- `initialize_rendering_parameters`: Initializes multiple rendering parameter sets by calling a library routine with different combinations of source and destination addresses, and various control values.
- `reset_rendering_parameters`: Clears a global variable to zero and then initializes multiple rendering parameter sets by calling a library routine with identical source and destination addresses, and various control values.
- `update_object_position`: Copies specific fields from a source structure to a target structure, updates a counter value, and performs arithmetic operations on position coordinates based on input data.
- `read_cia_timers`: Reads values from multiple CIA timer registers and stores them in local variables, then returns immediately.
- `frag_tst_bne_lea_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `adjust_vehicle_speed`: Tests a flag in a structure, checks specific bits in another field, and adjusts a speed value by adding or subtracting two units based on the bit test results.
- `adjust_speed_factor`: Updates a speed-related factor by calculating a multiplication result, shifting it right by 4 bits, and then subtracting the result from a global variable.
- `frag_move_bra`: Short code fragment that copies 16 to the memory at an offset from a3, then jumps to another point in the code.
- `update_speed_factor`: Updates a speed-related factor by calculating a multiplication result, shifting it right by 2 and 8 bits, then subtracting the result from a global variable.
- `frag_cmpi_ble_move_bge_rts`: Short code fragment that compares the memory at an offset from a3 with 3, then branches if the comparison was less or equal, then copies 3 to the memory at an offset from a3, then compares the memory at an offset from a3 with 65533, then branches if the comparison was greater or equal, then copies 65533 to the memory at an offset from a3, then returns.
- `frag_tst_beq_lea_bsr_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_tst_beq_bpl_add_bra`: Short code fragment that copies 1 to d1, then copies the memory at a0 to d0, then tests d0, then branches if the last result was zero, then branches if the last result was not negative, then adds d1 to d0, then jumps to another point in the code.
- `tiny_sub_move_rts`: Small routine of 3 instructions that subtracts d1 from d0, then copies d0 to (a0), then returns.
- `decrease_velocity_components`: Decreases three velocity components stored at offsets 52, 26, and 44 of a structure by scaled values based on a byte at offset 32, with clamping to zero when the result would be negative.
- `frag_move_muls_asr_add_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then multiplies d0 by the memory at an offset from a3 (signed), then shifts d0 right by 2, then multiplies d0 by a fixed memory address (signed), then shifts d0 right by 7, then adds d0 to the memory at an offset from a3, then shifts  right by the memory at an offset from a3, then returns.
- `check_movement_conditions`: Compares a value with specific constants and branches based on comparison results to handle different movement scenarios.
- `frag_cmpi_bge_addi_asr_bra`: Short code fragment that compares the memory at an offset from a3 with 4, then branches if the comparison was greater or equal, then adds 1 to the memory at an offset from a3, then shifts  right by the memory at an offset from a3, then jumps to another point in the code.
- `adjust_counter_and_speed`: Reduces a counter value and adjusts speed components by applying right shifts and multiplications, then clamps the speed component to a maximum value of 140.
- `modify_movement_parameters`: Modifies movement parameters based on bit tests and increment/decrement operations, with conditional adjustments to a speed component that can be clamped to zero.
- `calculate_and_clamp_value`: Calculates a value using table lookup, multiplication, addition, and division operations, then clamps the result to a maximum of 140.
- `update_timer_and_flags_2`: Updates a timer value by subtracting 50, compares it with another value, and sets a flag in a global variable when conditions are met.
- `update_timer_and_flags`: Updates a timer value by subtracting 20, sets a flag in a global variable, performs a subtraction operation on another global variable, and handles conditional updates to a third global variable.
- `adjust_global_variable`: Adjusts a global variable by subtracting its right-shifted value plus one, then clears bit 1 of another global variable if the result falls within a specific range.
- `frag_btst_beq_subi_bgt_clr_tst_bset_rts`: Short code fragment that tests bit 2 of the memory at an offset from a3, then branches if the last result was zero, then subtracts 30 from the memory at an offset from a3, then branches if the comparison was greater, then clears the memory at an offset from a3, then tests the memory at an offset from a3, then branches if the comparison was greater, then sets bit 3 of the memory at an offset from a3, then returns.
- `frag_lea_move_asl_cmp_beq_blt_addi_bra`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to d2, then shifts d2 left by 1, then copies an indexed entry from a0 to d3, then copies a location in the code to d1, then compares d3 with d1, then branches if the last result was zero, then branches if the comparison was less, then adds 2 to d1, then jumps to another point in the code.
- `populate_memory_structure`: Populates a memory structure with calculated values derived from input parameters, including byte assignments and bitwise operations on multiple fields.
- `frag_lea_adda_move_clr_rol_sub_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds an address to a0, then copies 11039 to d7, then clears d1, then copies the memory just below a0 (moving a0 down) to d2, then rotates d1 left by d2, then subtracts d2 from d1, then loops back while counting down d7, then returns.
- `process_movement_and_update_2`: Processes movement calculations by performing arithmetic operations on velocity components, updates global variables based on conditions, and handles branching logic.
- `frag_add_sub_bra`: Short code fragment that adds the memory at an offset from a3 to d5, then subtracts d6 from d5, then jumps to another point in the code.
- `process_movement_and_update`: Processes movement calculations by performing arithmetic operations on velocity components, updates global variables based on conditions, and modifies memory locations with calculated values.
- `update_rendering_coordinates_2`: Calculates rendering coordinates by combining various input values, stores the results in memory locations, and configures blitter registers for graphics operations.
- `update_rendering_coordinates`: Calculates rendering coordinates by combining various input values, stores the results in memory locations, and then branches to a specific location.
- `frag_move_rts_3`: Short code fragment that copies 1024 to the memory at an offset from a6, then returns.
- `frag_cmpi_bge_move_rts`: Short code fragment that compares the memory at a5 with 65521, then branches if the comparison was greater or equal, then copies 65521 to the memory at a5, then returns.
- `frag_cmpi_ble_move_rts`: Short code fragment that compares the memory at a5 with 399, then branches if the comparison was less or equal, then copies 399 to the memory at a5, then returns.
- `store_coordinates_2_2`: Writes multiple word values to memory locations pointed to by address registers.
- `initialize_dma_registers`: Initializes multiple DMA control registers for graphics operations by setting specific values in various hardware registers including BLTCON0, BLTSIZE, and DMACON.
- `store_coordinates_2`: Writes multiple word values to memory locations pointed to by two address registers, performing arithmetic operations on input word values.
- `store_coordinates`: Writes multiple byte values to memory locations pointed to by two address registers, performing arithmetic operations on input word values before storing the results.
- `frag_lea_clr_cmp_ble_addi_bra`: Short code fragment that loads the address of a location in the code into a5, then clears d1, then compares d0 with an indexed entry from a5, then branches if the comparison was less or equal, then adds 2 to d1, then jumps to another point in the code.
- `frag_mulu_rts`: Short code fragment that multiplies d1 by 6 (unsigned), then returns.
- `iterate_and_check`: Iterates through a table using a byte index, performs arithmetic operations on the index, and checks for termination conditions in two data structures.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `read_vsync_flag`: Reads a byte from a global variable, compares it with 56, and branches if greater.
- `configure_blitter`: Sets up blitter hardware registers with specific values for graphics operations, including enabling DMA channels and configuring bit block transfer parameters.
- `scale_vector`: Performs division and multiplication operations on word values to scale vector components, then applies offset adjustments to the results before returning them.
- `setup_dma_channels`: Configures DMA channels by writing specific values to custom hardware registers, enabling multiple DMA transfers through a nested loop structure that iterates based on a global variable's value.
- `validate_and_update`: Compares a value with a memory location and branches based on equality, calling another routine when the condition is not met, then updates a global variable.
- `setup_graphics_parameters`: Calls a graphics routine and writes multiple long word values to memory locations relative to a register, storing various parameters for bit block transfer operations.
- `handle_audio_interrupts`: Reads interrupt status from hardware register, checks for specific bit condition, executes audio processing routines, updates audio registers, and returns to main execution flow.
- `initialize_audio_system`: Initializes audio hardware by setting up volume registers, clearing sound buffers, and configuring channel parameters while managing joystick input status.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_registers`: Updates audio hardware registers by processing vehicle data, calculating values from input parameters, and writing results to multiple audio channel registers.
- `update_vehicle_data`: Processes vehicle state information including speed, position, and input handling, updating global variables and hardware registers accordingly.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `update_speed_and_position`: Updates speed and position values based on input data, with bounds checking and clamping to specific ranges.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_addi_rts`: Short code fragment that copies an address to a fixed memory address, then copies 26372 to a fixed memory address, then adds 56 to the memory at an offset from a7, then copies a fixed memory address to d3, then returns.
