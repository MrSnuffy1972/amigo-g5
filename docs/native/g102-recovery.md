# Game 102 (PinballIllusions v2.2 AGA 0710): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00102). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3358874 top-level bytes in 32 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 236 of 236 named (8 author symbols), 236 of 236 described (103 by rule, 114 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2244210 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4224 of 4225 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 181336 |
| code | 13130 |
| data | 3164368 |
| padding | 40 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| PinballIllusionsAGA.slave | 1 | 1065 | 79 |
| Pinball | 2 | 543 | 11 |
| lowlevel.library | 1 | 1620 | 78 |
| nonvolatile.library | 1 | 997 | 68 |
| Table001.bin (raw code file, load address unknown) | 1 | 0 | 0 |
| Table002.bin (raw code file, load address unknown) | 1 | 0 | 0 |
| Table003.bin (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table001.bin: high-entropy data file (7.70 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table002.bin: high-entropy data file (7.68 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table003.bin: high-entropy data file (7.69 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/intro.bin: high-entropy data file (7.81 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/main.bin: high-entropy data file (7.81 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/menudata.bin: high-entropy data file (7.63 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/music001.bin: high-entropy data file (7.76 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/table001.mnu: high-entropy data file (7.66 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/table002.mnu: high-entropy data file (7.67 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/table003.mnu: high-entropy data file (7.67 bits/byte), classified as packed data
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table001.bin: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table002.bin: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table003.bin: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 3 never-loaded region(s), 2244210 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### PinballIllusionsAGA.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_bclr_move_lea_st_movea_addq_rts`: Short code fragment that clears bit 13 of d4, then copies d4 to the memory at an offset from a0, then copies a0 to d0, then loads the address of a location in the code into a0, then copies d4 to the memory at a0, then sets the memory at an offset from a0 to all ones, then copies d0 to a0, then adds 2 to the top of the stack, then returns.
- `frag_move_rts_8`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_tst_beq_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then tests a location in the code, then branches if the last result was zero, then copies a location in the code to a fixed memory address, then tests a location in the code, then branches if the last result was zero, then copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_cmpi_beq_bset_bra`: Short code fragment that copies a fixed memory address to d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then sets bit 12 of d0, then jumps to another point in the code.
- `frag_bclr_rts`: Short code fragment that clears bit 12 of d0, then returns.
- `return_constant_15`: Returns the constant an address in d0 to the caller without any other effect.
- `call_library_vector_888`: Library stub: loads a library base from a global variable and calls the library function at offset minus 888 of that base, returning its result to the caller.
- `decrement_and_extend`: Decrements a long word in a register by one, sets a byte conditionally based on the result, then extends the byte to a long word before returning.
- `calculate_and_store_value`: Performs arithmetic operations on data from a memory location, including multiplication, addition, division, and bit manipulation, then stores the final result in another memory location.
- `initialize_dos_library_2`: Initializes a DOS library structure by clearing memory at a location, setting specific values including a string identifier, and handling conditional branches based on data validation.
- `validate_and_copy_data`: Validates data based on a comparison with a constant value, then copies data from one memory location to another using a lookup table and pointer arithmetic.
- `frag_move_btst_bne_bra`: Short code fragment that copies a location in the code to d0, then tests bit d1 of d0, then branches if the last result was not zero, then copies 28 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_and_validate_disk_data`: Copies data from a fixed location to another memory area, performs character manipulation by adding a constant value to a byte, and handles string operations.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 20 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_addi_rts_3`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `update_and_process_flags`: Updates flags in a structure and processes a counter value, calling another routine multiple times while modifying data in memory locations.
- `initialize_and_setup_system`: Initializes system structures and sets up memory management by allocating resources, configuring hardware registers, and establishing system components using library calls.
- `initialize_dos_library`: Initializes a DOS library handle by opening the library, setting up a message port, waiting for messages, and processing task-related data from received messages.
- `initialize_and_process_structure`: Initializes a data structure by copying values from multiple sources, performs memory operations on the structure, and calls library functions for further processing.
- `frag_bsr_movea_jsr_lea_bra`: Short code fragment that calls initialize_dos_library, then copies d7 to a0, then calls another routine, then copies d7 to a1, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_string_and_allocate_memory_2`: Processes string data by parsing characters, calculating buffer sizes, allocating memory through library calls, and copying character sequences.
- `update_and_validate_values_2`: Updates numerical values in a data structure based on comparisons with other values, validates results through multiple conditional checks, and performs character-by-character comparison between two memory regions.
- `update_and_validate_values`: Updates numerical values in a data structure based on comparisons with other values, validates results through multiple conditional checks, and calls library functions to manage memory allocation.
- `manage_memory_and_process_data`: Manages memory allocation and data processing through multiple library calls, handles conditional logic for different data states, and performs arithmetic operations on memory addresses.
- `frag_bsr_movea_move_moveq_bra`: Short code fragment that calls initialize_dos_library, then copies d7 to a0, then calls another routine, then copies d7 to the memory at an offset from a0, then loads 255 into d0, then jumps to another point in the code.
- `frag_moveq_not_bra`: Short code fragment that loads 0 into d0, then loads 46 into d1, then inverts d1, then jumps to another point in the code.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_2`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `frag_move_lsl_rts_3`: Short code fragment that copies the memory at an offset from a4 to d7, then shifts d7 left by 2, then returns.
- `swap_and_shift_bytes`: Swaps bytes in a register, performs byte operations on data from memory, and manipulates pointers while processing a sequence of bytes.
- `allocate_and_setup_structure`: Allocates memory for a data structure using library calls, initializes its fields, and sets up pointers for further processing while handling potential errors in the allocation process.
- `allocate_and_setup_structure_2`: Allocates memory for a data structure using library calls, initializes its fields, and sets up pointers for further processing while handling error conditions through conditional branches.
- `process_string_and_allocate_memory`: Processes string data by parsing characters, calculating buffer sizes, allocating memory through library calls, and copying character sequences to the allocated memory.
- `compare_and_validate_data`: Compares data from multiple memory locations using a helper routine, validates results, and returns a success or failure indicator based on comparison outcomes.
- `frag_move_cmpm_bne_tst_movea_rts`: Short code fragment that copies a0 to the stack, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `frag_move_beq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `frag_moveq_lea_bsr_move_movea_rts`: Short code fragment that loads 10 into d0, then loads 2 into d1, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies d0 to a0, then returns.
- `frag_cmpi_beq_bra`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts`: Short code fragment that copies a location in the code to the stack, then returns.
- `frag_movea_lea_move_bra`: Short code fragment that copies a fixed memory address to a0, then loads the address of the memory at an offset from a0 into a0, then loads the address of a location in the code into a1, then copies the memory at a0 to the memory at a1, then loads the address of a location in the code into a1, then copies a1 to the memory at a0, then jumps to another point in the code.
- `frag_cmpi_beq_bra_2`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts_2`: Short code fragment that copies a location in the code to the stack, then returns.
- `patch_interrupt_vectors`: Modifies interrupt vector entries by storing a pointer to another routine in multiple global variables, then calls that routine and returns.
- `frag_cmpi_beq_bra_3`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts_3`: Short code fragment that copies a location in the code to the stack, then returns.
- `update_memory_pointers_2`: Updates memory pointers by copying data from one location to another, then calling a routine to restore saved registers before returning.
- `frag_cmpi_beq_bra_4`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_8`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts_4`: Short code fragment that copies a location in the code to the stack, then returns.
- `update_memory_pointers`: Updates memory pointers by copying data from one location to another, then calling a routine to restore saved registers before returning.
- `frag_cmpi_beq_bra_5`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_9`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts_5`: Short code fragment that copies a location in the code to the stack, then returns.
- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_cmpi_beq_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then compares d0 with an address, then branches if the last result was zero, then copies a location in the code to the stack, then returns.
- `return_constant_10`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_move_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 to d0, then compares d0 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_movem_moveq_rts`: Short code fragment that copies an address to the memory at an offset from a1, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `frag_movem_move_rts`: Short code fragment that restores saved registers from the stack, then copies a location in the code to the stack, then returns.
- `frag_moveq_movem_move_cmpi_bne_bsr_bra`: Short code fragment that loads 0 into d0, then saves registers on the stack, then copies a1 to d2, then copies d0 to d3, then compares the memory at a1 with an address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_pea_move_rts`: Short code fragment that pushes the address of a location in the code onto the stack, then copies a location in the code to the stack, then returns.
- `frag_tst_bne_pea_move_addq_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then tests d0, then branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_movem_tst_rts`: Short code fragment that restores saved registers from the stack, then tests d0, then returns.
- `frag_move_cmp_beq_bne_moveq_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a1, then branches if the last result was zero, then copies a location in the code to d0, then compares d0 with a1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_move_rts_6`: Short code fragment that copies a location in the code to the stack, then returns.
- `fill_memory_pattern`: Obtains a pointer from another routine, writes a fixed word pattern and a routine address into a memory region, then writes a different byte pattern into a second region and returns a combined pointer and size.
- `return_constant_11`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `push_a6_offset_and_error_vector`: Exchanges d0 with a6, subtracts d0 from the stack pointer, subtracts six more from the stack, pushes the longword at offset minus four from a6, pushes address ten, then pushes the longword from the program-counter-relative table and returns.

### Pinball

- `Begin`: Initializes the font, opens graphics and intuition libraries, and opens the dos library, storing the handles in a global variable.
- `store_value_offset_28`: Stores the value five into offset 28 of the structure in a5, then branches away.
- `frag_move_bra`: Short code fragment that copies 6 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 7 to the memory at an offset from a5, then jumps to another point in the code.
- `SetCopper`: Disables copper copy mode by clearing the copper control register and waits for the copper to finish before returning.
- `InitFont`: Walks a table of short values, writing each running total into the following slot and advancing by four bytes, repeating the process ten times.
- `ShowErrors`: Scans a zero-terminated string of return codes and, when it finds an empty entry, displays the internal error requester, otherwise it returns.
- `LoadSeg`: Loads a data file from disk and, if it is a valid ILUS chunk, decompresses it and relocates the pointers inside the loaded segment so they point at their final addresses.
- `UnLoadSeg`: Walks a segment table, clearing the high bit of the first negative entry and freeing that segment, otherwise it returns when the table is exhausted.
- `GetDisk`: Stores d0 into a global variable, converts it to a character, locks a disk by name, copies five longwords from a graphics table into a swap buffer in a loop, clears the remaining entries, then waits for the disk to be ready while polling the CIA port register before unlocking and returning a status value.
- `DeCrunch`: Copies the header fields from a packed data block pointed to by a0 into the block itself, then copies eight bytes into a stack buffer.

### lowlevel.library

- `return_minus_one`: Library code that loads the value minus one into register d0 and returns immediately.
- `return_constant_12`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_lowlevel_devices_2`: Initializes a device structure by storing the base pointer and a second pointer, clearing several fields, and registering three handlers, then opens graphics and intuition libraries and sets up a timer with a keyboard handler.
- `initialize_lowlevel_devices`: Stores a pointer plus 500 into a structure, sets a flag word, then repeatedly calls a low-level library routine and, while it succeeds, opens and initializes devices, storing their handles at offsets 64, 44, 68, and 72 before returning the structure pointer.
- `release_structure_entry_return_zero`: Library code that reads a longword from the structure at offset 64 in a5, calls two library functions, then returns zero.
- `increment_and_return_a6`: Library code that increments a 16-bit value at offset 32 in a6 by one, copies a6 into d0, and returns.
- `frag_subq_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then loads 0 into d0, then returns.
- `manage_display_state`: Manages display state by checking a condition, performing graphics operations, and updating status flags based on the results of those operations.
- `update_display_state`: Clears bit 0 of a status byte at offset 109, conditionally sets bit 3 based on the previous value, and performs conditional calls to library functions based on bit states.
- `update_structure_byte_via_callback`: Writes a byte from register d1 into a structure at offset 52, then calls a function via a pointer found at offset 52 of a base structure and handles the result.
- `frag_movea_moveq_move_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then returns.
- `tiny_addq_moveq_rts`: Small routine of 3 instructions that adds 1 to (a1), then loads 0 into d0, then returns.
- `frag_tst_bne_subq_bpl_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a5, then branches if the last result was not negative, then jumps to another point in the code.
- `decrement_and_branch`: Decrements a byte value at offset 36 of the structure in a6 and branches if the result is not zero.
- `check_device_status`: Checks a signed value in a structure and calls a routine based on its sign; if positive, updates a buffer with the result of another call and performs conditional device state management.
- `build_and_post_event_record`: Library code that calls a library function, stores its result and two bytes into a structure, then branches on a check to set a word at offset 38 before calling more library functions and returning.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `frag_jsr_tst_bne_move_cmp_rts`: Short code fragment that calls another routine, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies d7 to the memory at an offset from a5, then calls another routine, then compares d7 with the memory at an offset from a5, then returns.
- `handle_input_operations`: Processes input device operations by checking device states, managing hardware registers, and calling helper routines to configure input handlers based on device status.
- `tiny_tst_seq_rts`: Small routine of 3 instructions that tests d1, then sets d1 if the last result was zero, then returns.
- `frag_movem_movea_jsr_tst_beq_moveq_rts`: Short code fragment that saves registers on the stack, then copies a6 to a5, then copies the memory at an offset from a6 to a6, then calls another routine, then tests the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `configure_hardware_registers`: Configures hardware registers by setting specific bits in memory locations, performs system calls to initialize hardware components, and handles error conditions through bit testing.
- `frag_move_bne_moveq_rol_movea_bra`: Short code fragment that copies a6 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then branches if the last result was not zero, then loads 14 into d1, then rotates d1 left by 8, then copies 65742 to d0, then copies an address to a1, then jumps to another point in the code.
- `set_hardware_bit`: Sets specific bits in hardware registers using bit manipulation operations and performs system calls to configure low-level hardware components.
- `frag_tst_bne_moveq_rol_move_movea_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then loads 14 into d1, then rotates d1 left by 8, then copies 206 to d0, then copies an address to a1, then jumps to another point in the code.
- `configure_and_update_registers`: Configures hardware registers by setting and clearing bits, performs arithmetic calculations on register values, and updates memory locations with computed results.
- `frag_move_beq_movea_jsr_movem_clr_rts`: Short code fragment that copies a6 to the stack, then copies a1 to the stack, then branches if the last result was zero, then copies the memory at an offset from a1 to d0, then copies the memory at an offset from a1 to a6, then calls another routine, then restores saved registers from the stack, then clears the memory at an offset from a1, then copies the top of the stack to a6, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `return_tristate_check_result`: Library code that calls a library function, then returns zero, one, or minus one depending on whether the first and second success checks succeed.
- `calculate_division_result`: Performs division calculations using values from memory locations, handling negative numbers and overflow conditions while returning the computed result.
- `frag_moveq_bra`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `compute_scaled_value`: Computes a scaled value by performing arithmetic operations on input data, handling various conditional branches based on comparison results before returning the final value.
- `handle_input_device_operations`: Manages input device operations by checking device states, allocating resources, configuring hardware registers, and handling communication with input devices through library calls.
- `set_joystick_bits`: Sets specific bits in a status byte based on joystick input read from hardware registers, then jumps to another routine.
- `read_joystick_input`: Reads joystick input from hardware registers and stores the result in a memory location, setting specific bits in a status byte based on the input.
- `frag_or_move_bra`: Short code fragment that merges an address into d7, then copies d7 to the memory at a2, then jumps to another point in the code.
- `set_input_flag_and_process`: Sets a specific bit in a global status byte and processes input flags from hardware registers, updating a global variable with the results.
- `update_input_flags_2`: Processes input flag states and updates a global variable based on potgo register readings, then sets a bit in a status byte at offset 13 of a structure.
- `update_input_flags`: Sets specific bits in a global status byte and performs bit operations on a global array based on input values, then returns.
- `update_flag_bits`: Updates flag bits based on input values and performs bit operations on global variables, then returns.
- `frag_move_bclr_movem_rts`: Short code fragment that copies d7 to the memory at an offset from a2, then clears bit 1 of the memory at an offset from a5, then copies d6 to d0, then restores saved registers from the stack, then returns.
- `frag_cmp_bne_or_move_bra`: Short code fragment that compares d7 with the memory at an offset from a2, then branches if the last result was not zero, then merges an address into d6, then copies 16384 to the memory at a2, then jumps to another point in the code.
- `update_flag_value`: Updates a flag value by comparing a word with a constant, then stores the result back to memory after performing bit operations on other registers.
- `frag_swap_move_bsr_or_ori_bra`: Short code fragment that swaps the halves of d3, then copies d3 to d6, then swaps the halves of d7, then copies an indexed entry from a3 to d7, then calls another routine, then merges d0 into d6, then merges an address into d6, then jumps to another point in the code.
- `update_game_state`: Updates game state by comparing values, calling other routines, and modifying memory locations based on conditional logic and bit operations.
- `frag_movea_move_andi_or_ori_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to the memory at an offset from a2, then copies 8202 to d0, then copies d0 to the memory at a2, then masks the memory at an offset from a2 with 191, then merges d7 into d6, then merges an address into d6, then jumps to another point in the code.
- `frag_move_bsr_beq_bra`: Short code fragment that copies 12289 to the memory at a2, then calls another routine, then branches if the last result was zero, then copies 8202 to the memory at a2, then jumps to another point in the code.
- `frag_move_subq_cmp_bge_ori_bra`: Short code fragment that copies d0 to d6, then copies the memory at a2 to d0, then subtracts 1 from d0, then compares d0 with 12288, then branches if the comparison was greater or equal, then copies 12296 to d0, then copies d0 to the memory at a2, then merges an address into d6, then jumps to another point in the code.
- `process_bit_pattern_logic`: Performs bitwise logical operations on a 16-bit value from register d7 including shifts, XOR, AND, and OR operations, then returns the final result in register d1.
- `dispatch_via_a5_pointer`: Library code that checks bit 2 of a byte at offset 109 in a1, and if it is set, loads pointers from offsets 76, 18, and 14 of that structure before jumping to the address in a5.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `handle_input_device`: Handles input device operations by checking status flags, performing library calls, updating device states, and managing game port interactions.
- `process_input_events`: Processes input events from a device by testing values and performing bit operations on data from memory locations before storing computed results.
- `process_game_input`: Processes game input by shifting and combining data values, comparing against specific constants, and updating memory locations based on conditional branches.
- `frag_cmp_bne_moveq_move_movea_jsr_bra`: Short code fragment that compares d0 with 1, then branches if the last result was not zero, then loads 0 into d0, then copies 61440 to d0, then copies a6 to the stack, then copies the memory at an offset from a6 to a6, then calls another routine, then copies the top of the stack to a6, then calls another routine, then jumps to another point in the code.
- `process_memory_data`: Tests a byte register and branches based on its value, then performs bit operations on data from memory locations before storing a computed pointer in a global structure.
- `frag_moveq_move_addq_movem_rts`: Short code fragment that loads 0 into d0, then copies d0 to the memory at an offset from a3, then adds 4 to a7, then loads 1 into d0, then restores saved registers from the stack, then returns.
- `setup_display_and_audio`: Initializes display and audio hardware by setting up memory pointers, configuring hardware registers with specific bit patterns, and calling library functions to perform system-level operations.
- `clear_and_set_bits`: Clears and sets specific bits in memory locations using bit manipulation operations, then calls a library function to perform hardware-related tasks.
- `clear_and_set_bits_2_2`: Clears and sets specific bits in memory locations using bit manipulation operations, then calls a library function to perform hardware-related system operations.
- `clear_and_set_bits_2`: Clears and sets specific bits in memory locations using bit manipulation operations, then calls a library function to perform hardware-related tasks with different parameters.
- `update_linked_list_node`: Calls a routine to retrieve a pointer from a list, then updates a linked list by setting the first element of a structure to the retrieved pointer and setting the second element of that structure to the next pointer in the list, before calling two subsequent routines.
- `process_keyboard_flag`: Reads the keyboard serial register, inverts it, rotates the result right by one bit, then calls the handler list routine and updates a flag word at offset 40 of the structure in a4 when the processed value matches a specific mask.
- `store_masked_flag_word`: Checks bit 7 of the byte in d2 and, if that bit is clear, stores d2 into the word at offset 42 of the structure in a4, otherwise it returns.
- `mask_handler_flag`: Copies d2 into d1, clears bit 7 of that value, compares it against the word at offset 42 of the structure in a4, and if they differ sets that word to all ones, copies d2 into d0, subtracts 249 from d2, and loads a pointer from offset 252 into a1.
- `call_each_handler_in_list`: Library code that walks a linked list of handler nodes starting from a1, calling the function at offset 18 of each node until the list ends, then restores registers and returns.
- `frag_move_rts_7`: Short code fragment that copies the memory at an offset from a6 to d0, then returns.
- `initialize_resource`: Saves registers on the stack, calls library functions to allocate and initialize a resource, sets up pointers and flags in a structure, then returns the initialized resource handle.
- `frag_jsr_movea_exg_moveq_movem_rts`: Short code fragment that calls another routine, then copies 22 to a1, then exchanges d0 and a1, then calls another routine, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `cleanup_resource`: Checks if a pointer is zero, clears a flag in a global structure, then calls library functions to release allocated resources before returning.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_input_and_notify`: Decrements a 32-bit counter at offset 34 of the structure in a5 when the byte at offset 50 is non-zero and the counter reaches zero, then copies the value at offset 38 into offset 34.
- `store_state_and_notify_changes`: Library code that stores a 32-bit state value at offset 46 of the structure, calling a routine first when the top nibble changes from a non-zero value.
- `process_input_byte_pair`: Reads two consecutive bytes from the buffer in a2 into d0 and d1, then uses d0 as a bit mask to test d2 and d7, setting bit 7 of d1 when the d0 mask is set in d7, otherwise it returns.
- `post_shifted_input_event`: Copies the longword at offset 42 to offset 34 of the structure in a5, shifts the value at offset 30 left by 8 bits, combines it with d1, calls a routine at offset 12 to post the event, then jumps back to an earlier routine.
- `post_input_event_message`: Library code that builds an input event record from the code in d0, setting flag bits when d0 matches a stored value or equals 120, sends it through library calls, then updates a stored value in the structure at a5.
- `initialize_input_handler`: Initializes an input handler structure with pointers to process routines and configuration data, then sets up input device mapping and returns a status code.
- `iterate_structure_elements`: If the input pointer is non-zero, it retrieves a secondary structure pointer, updates two bytes at offsets 68 and 69 of the primary structure, and executes a loop sixteen times calling two functions from the secondary structure before calling two final functions.

### nonvolatile.library

- `return_negative_one`: Returns the value -1 in the data register d0 and returns.
- `init_nonvolatile_structure`: Initializes a structure pointed to by d0 by storing the a0 and a6 registers at offsets 36 and 40, writes the value 36 to the word at offset 22, then calls the library at offset -558 in a6 twice with pointers from offsets 110 and 64 before calling another routine and returning the structure pointer in d0.
- `initialize_library_2`: Initializes library state by decrementing a counter, calling validation routines, and updating global variables based on conditional checks.
- `validate_and_update`: Checks if a flag is zero, loads a string from memory, calls library functions to process it, updates a global counter, and clears a bit in a structure's status byte.
- `frag_tst_bne_bsr_addq_bclr_move_movem_r`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then calls another routine, then adds 1 to the memory at an offset from a5, then clears bit 3 of the memory at an offset from a5, then copies a5 to d0, then restores saved registers from the stack, then returns.
- `decrement_counter`: Decrements a counter in a structure, checks if it reaches zero, and if so, calls other routines to process data and clears a specific bit in the structure's status byte.
- `frag_tst_beq_bset_moveq_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `process_structure_data`: Saves registers on the stack, retrieves pointers from a structure, calls library functions to process data, and returns a value from the structure's memory.
- `frag_movea_jsr_move`: Short code fragment that copies the memory at an offset from a5 to a1, then calls another routine, then copies 0 to the memory at an offset from a5.
- `frag_movea_jsr_move_2`: Short code fragment that copies the memory at an offset from a5 to a1, then calls another routine, then copies 0 to the memory at an offset from a5.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `return_constant_13`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_data_structure`: Sets up a data structure by copying pointers, initializing fields with specific values, and managing memory pointers through a series of moves and updates.
- `process_data_block`: Processes a data block by iterating through a structure, updating pointers and counters, and performing division operations on a value before incrementing the structure pointer.
- `process_data_structure`: Processes memory structures by checking conditions, calling helper routines, and performing operations on data pointers when certain criteria are met.
- `copy_and_compare_strings`: Copies bytes from one memory location to another in a loop, compares characters between pointers, and calls a utility function based on comparison results.
- `frag_move_tst_bne_bra`: Short code fragment that copies d3 to the memory at a4 (advancing a4), then tests the memory at a4, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_addq_movem_rts`: Short code fragment that adds 1 to a3, then restores saved registers from the stack, then returns.
- `frag_move_and_beq_moveq_rts`: Short code fragment that copies d2 to d0, then masks d0 with an address, then branches if the last result was zero, then loads 0 into d0, then returns.
- `modify_file_permissions_2`: Modifies file permissions by reading file information, calculating permission values, updating file attributes, and setting protection bits through library calls when a condition is satisfied.
- `validate_path_segments_2`: Validates path segments in two memory locations to ensure they are valid and not longer than 31 characters, then performs several conditional operations based on the validation results.
- `validate_path_segments`: Checks if path segments in two memory locations are valid and not longer than 31 characters, then performs several conditional operations based on the results.
- `handle_library_operations`: Validates input pointers, calls library functions to check handler pointers, and returns a result based on the success of those operations.
- `frag_suba_move_movem_addq_rts`: Short code fragment that subtracts a2 from a2, then copies a2 to d0, then restores saved registers from the stack, then adds 4 to a7, then returns.
- `free_structure_data`: If a pointer in a0 is not zero, retrieves a pointer from offset -4 of that structure and calls a routine using the library base in a6 to free it.
- `dispatch_and_combine_results`: Validates input pointers, calls library functions to process data, combines results from multiple operations into a single value, and returns the combined result.
- `frag_moveq_move_movem_addq_rts`: Short code fragment that loads 0 into d6, then copies d6 to d0, then restores saved registers from the stack, then adds 8 to a7, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `clear_structure_head`: Clears the longwords at offsets 0 and 4 of the structure pointed to by d0 and returns without modifying any registers.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `return_constant_14`: Returns the constant an address in d0 to the caller without any other effect.
- `tiny_clr_rts`: Small routine of 2 instructions that clears (a2)+, then returns.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `process_file_info`: Processes file information by calling library functions to retrieve file details, performing calculations on size and position values, and updating result variables based on conditional checks.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_moveq_move_movea_movem_rts`: Short code fragment that loads 0 into d0, then copies d0 to d3, then copies the top of the stack to a0, then copies d3 to the memory at a0 (advancing a0), then copies d0 to the memory at a0 (advancing a0), then restores saved registers from the stack, then returns.
- `initialize_library_3`: Initializes a library routine by calling a function with a parameter, then checks if another global variable is non-zero before proceeding to execute further initialization steps.
- `copy_and_process_data`: Copies bytes from a source buffer to a local stack area, processes a global variable table, and updates a library structure member with a return value from another routine.
- `initialize_library`: Initializes a library routine by calling a function with a parameter, then checks if another global variable is non-zero before proceeding to call additional functions.
- `frag_move_beq_moveq_movea_jsr_rts`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was zero, then copies a6 to the stack, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `check_handler_pointers`: Pushes a register on the stack, clears register d7, loads a pointer from offset 60 of the structure in a6, and branches away when that pointer is zero after testing two memory locations.
- `run_library_allocation_sequence`: Saves several registers, then calls a sequence of library handlers that allocate a block, store a stack address into it, and run further handlers depending on whether each call returns zero, before restoring the stack and returning a pointer.
- `call_library_handlers_2`: Saves the value in d5 into d1 and calls the library handler at offset -126 in a6, then loads a stack pointer from d7, pops a value into d0, and restores two base pointers from offsets 40 and 44 of the structure in a5 before calling the routine at offset -210 in a6.
- `call_library_handlers`: Calls the library routine at offset -126 in a6 three times with the values from d5, d6, and a3 in d1, then restores the saved registers and returns the value of d7 in d0.
- `check_pointers_and_call`: Pushes d7 and several registers onto the stack, sets d7 to 3 and copies a6 into a5.
- `handle_library_dispatch`: Clears a4, calls the library routine at offset -126 in a6 and saves the result in d6, then loads a value from offset 24 of the stack into d1 and sets d2 to -2 before calling the library routine at offset -84.
- `dispatch_library_responses`: Copies d0 into d1 and calls a library routine at offset -126 in a6, then loads a value from offset 28 of the stack into d1 and the top stack word into d2 before calling the library routine at offset -30.
- `dispatch_conditional_call`: Calls a library routine, then compares the returned value against several constants and loads a specific value into register d7 when the result matches one of them.
- `dispatch_conditional_library_calls`: Sets d7 to one, selects a value from d1 based on whether d4 or d5 is zero, then calls two library handlers and invokes another routine with a5 and a6 swapped, restoring them before returning.
- `conditional_library_calls`: Skips the first library call when d5 is zero, then calls the library routine at offset -126 in a6 with d5, calls the one at offset -90 with d6, restores the saved registers, and returns the value of d7 in d0.
- `dispatch_library_sequence_2`: Pushes several registers onto the stack, clears d7, loads a pointer from offset 60 of the structure in a6 into d1, and returns immediately when that pointer is zero.
- `dispatch_library_sequence`: Reads a base pointer from offset 44 of the structure in a5, calls the library routine at offset -126, then branches to a second block when the result is zero that calls the routines at offsets -84, -126, -72, -90, -126, -72, and -126 in sequence, returning the final result in d0.
- `enumerate_files`: Enumerates files in a directory by calling library functions to examine file information, then processes each file entry and updates a counter.
- `frag_lea_tst_beq_move_jsr_movem_rts`: Short code fragment that loads the address of the memory at an offset from a7 into a7, then tests d3, then branches if the last result was zero, then copies d4 to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `update_file_attributes`: Updates file attributes by reading file information, modifying permission bits in a structure, and setting new file times using library functions.
- `process_directory_entries`: Examines directory entries using a library function, accumulates a count of processed items, and calls another routine to handle each entry before returning.
- `process_file_entries_2`: Processes file entries by calling library functions to examine files, then checks if the result is valid before continuing with further operations.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `process_file_entries`: Processes file entries by calling library functions to examine files, then checks if the result is valid before continuing with further operations.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `modify_file_permissions`: Modifies file permissions by reading file information, calculating permission values, updating file attributes, and setting protection bits using multiple library calls.
- `call_library_pair_zero`: Loads a routine address into a1, clears d0, calls the library routine at offset -414, saves its pointer, calls the one at offset -552 with the cleared d0, and returns zero.
