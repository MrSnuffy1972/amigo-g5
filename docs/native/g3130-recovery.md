# Game 3130 (chuck ii - son of chuck (1993)(core design)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03130). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802416 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 90 raw-word lines |
| Functions named and described | pass, 181 of 181 named (0 author symbols), 181 of 181 described (47 by rule, 125 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 8 of 8 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 796533 bytes, 175 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10849 of 12082 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 178 |
| data | 1463294 |
| unused | 338944 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf:bootblock | 1 | 9 | 2 |
| Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 3 |
| Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf:blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown) | 1 | 14650 | 124 |
| Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf:blocks 1300-1648 (bytes 665600-844288)#unpacked (raw code file, load address unknown) | 1 | 1961 | 51 |

## Cases handled

- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: custom-format (non-DOS) disk, 1529 non-empty blocks: matched against track-loaded segments
- chuck ii - son of chuck (1993)(core design)(disk 2 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1325 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-lgpwide): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 2-21 (bytes 1024-11264) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.63)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 25-25 (bytes 12800-13312) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 30-942 (bytes 15360-482816) hold a RNC1: Rob Northen RNC1 Compressor stream (467456 -> 51200 bytes)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1000-1496 (bytes 512000-766464) hold a RNC1: Rob Northen RNC1 Compressor stream (254464 -> 468853 bytes)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf:blocks 1000-1496 (bytes 512000-766464)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1576-1608 (bytes 806912-823808) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.44)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1616-1617 (bytes 827392-828416) outside the filesystem hold data, not code (opcode density 0.004, entropy 3.64)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1624-1626 (bytes 831488-833024) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.49)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1634-1646 (bytes 836608-843264) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.00)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1662-1665 (bytes 850944-852992) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.53)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1678-1679 (bytes 859136-860160) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.75)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1681-1700 (bytes 860672-870912) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.10)
- chuck ii - son of chuck (1993)(core design)(disk 1 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf: blocks 1730-1750 (bytes 885760-896512) outside the filesystem hold data, not code (opcode density 0.041, entropy 3.05)
- chuck ii - son of chuck (1993)(core design)(disk 2 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf: blocks 2-21 (bytes 1024-11264) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.63)
- chuck ii - son of chuck (1993)(core design)(disk 2 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf: blocks 25-25 (bytes 12800-13312) outside the filesystem hold data, not code (opcode density 0.016, entropy 1.90)
- chuck ii - son of chuck (1993)(core design)(disk 2 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf: blocks 30-957 (bytes 15360-490496) hold a RNC1: Rob Northen RNC1 Compressor stream (475136 -> 46080 bytes)
- chuck ii - son of chuck (1993)(core design)(disk 2 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf: blocks 1300-1648 (bytes 665600-844288) hold a RNC1: Rob Northen RNC1 Compressor stream (178688 -> 327680 bytes)
- chuck ii - son of chuck (1993)(core design)(disk 2 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf:blocks 1300-1648 (bytes 665600-844288)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- chuck ii - son of chuck (1993)(core design)(disk 2 of 2)/Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf: blocks 1650-1676 (bytes 844800-858624) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.42)
- 1 never-loaded region(s), 327680 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_dma_registers` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Writes several values to custom hardware registers at offset a fixed address, sets a destination address from a0 into a register at offset 32, and modifies d0 before writing it twice to offset 36. Kind: disk hardware/track check. Pass path: the branch taken when the hardware registers (ADKCON, DSKLEN, etc.) return expected values, likely the branch following the 'bsr.w' calls in the callers.
- `check_interrupt_status` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Calls another routine, tests bit 1 of a register at offset 31 of the custom hardware, and depending on the result, either calls another routine or writes specific values to registers at offsets a fixed address and a fixed address. Kind: disk hardware/track validation. Pass path: bne.b an address.
- `frag_move_tst_bpl_moveq` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1. Kind: disk hardware/track check. Pass path: the branch at an address (the instruction following the 'beq.b' which skips the zero-result path).
- `frag_move_addq_bclr_bset_rts` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns. Kind: disk hardware/sync check. Pass path: the branch at an address.
- `frag_moveq_move_bclr_bsr_bra` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code. Kind: disk hardware/track check. Pass path: the branch following the sub_34C56 call (likely the one not taken in the provided snippet, or the one that continues normal execution).
- `modify_control_register` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Saves d0 to the stack, calls another routine, and then conditionally clears bits 0 and 1 of d0 before writing the result to a fixed hardware register address and restoring d0. Kind: disk hardware/register check. Pass path: the branch following the loop/subroutine (e.g., the code following the dbra or the instruction after the subq.w/bne.b sequence).
- `frag_bsr_move_rts` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns. Kind: checksum or integrity trap. Pass path: sub_353D2 (the branch following the first call site's logic or the successful return from the routine).
- `modify_control_register_via_table` (blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)): Reads a word from a stack offset, fetches a byte from a fixed address, and performs bitwise operations and arithmetic on it. Kind: disk hardware/control register modification via table. Pass path: the branch following the 'bmi.b' instruction (where d1 is not negative).

## Functions


### Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf:bootblock

- `initialize_boot_data`: Loads the address of a location in the code into register a0, then stores that address at offset 128 of a global variable, and finally executes a trap instruction.
- `frag_lea_movea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies an address to a6, then copies 255 to d0, then copies the memory at a0 (advancing a0) to the memory at a6 (advancing a6), then loops back while counting down d0, then jumps to another point in the code.

### Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jmp_asr_bra`: Short code fragment that copies 1325 to a fixed memory address, then jumps to another point in the code, then copies a fixed memory address to d0, then shifts d0 right by 4, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `install_interrupt_handler_entry`: Writes two enable values to the DMA and interrupt control registers, stores a routine address and the address of a global slot in global slots, and writes a further control value.
- `frag_movem_move_rte`: Short code fragment that saves registers on the stack, then restores saved registers from the stack, then copies 16 to a fixed memory address, then returns from the exception.

### Chuck II - Son of Chuck (1993)(Core Design)(Disk 1 of 2).adf:blocks 1000-1496 (bytes 512000-766464)#unpacked (raw code file, load address unknown)

- `initialize_system`: Performs system initialization by configuring hardware registers, setting up interrupt vectors, and initializing DMA channels.
- `setup_display_tables`: Initializes display table pointers and configuration values in a structure, then returns after setting up various data structures.
- `update_score_buffer`: Increments a counter in a structure and uses it to index into a table of values, adding these values to a global accumulator and writing the resulting bytes into a formatted string buffer alongside static character constants.
- `update_timer_string`: Updates internal counters and calculates character values for a formatted time string, storing ASCII characters into a global buffer.
- `configure_rendering`: Configures rendering parameters by calculating values from object properties and setting up hardware registers for display.
- `update_animation_data`: Updates animation parameters for multiple objects, including position calculations and frame indexing, then stores the results in a structured data block.
- `update_audio_and_graphics`: Writes values to several registers, calls another routine, and if certain conditions are met, copies multiple values from a table into several global memory locations and calls another routine.
- `update_audio_and_graphics_parameters`: Checks the current vertical blanking status and updates audio frequency and volume registers based on values stored in global variables.
- `adjust_table_values`: Loops sixteen times, comparing nibbles of a word from a table with a value from a global variable and adjusting the global variable by subtracting or adding values based on the comparison results.
- `increment_table_values`: Loops eight times, comparing nibbles of a word from a table with a value from a global variable and adjusting the global variable by adding values based on the comparison results.
- `fill_data_table`: Loops seven times, writing pairs of words to a table at a specific offset, where the words are derived from two initial values that are incremented by 256 after each iteration.
- `update_structure_pointers`: Checks a hardware register, then performs a loop that updates several global variables using values from a structure, calls two other routines, and eventually calls a third routine after performing arithmetic on a value from a structure.
- `render_blitter_objects`: Calculates an offset into a table, then enters a complex sequence of loops that configure blitter registers and DMA to copy data from various source structures to destination areas, calling several routines and performing arithmetic on structure members.
- `initialize_memory_blocks`: Repeatedly loads an address into a0 and writes the constant value 65496 to offsets 6 and 10 of the memory at that address.
- `process_complex_data_structures`: A large routine that performs extensive table lookups, bit manipulation, and data copying across many different memory locations and structures using multiple loops.
- `initialize_huffman_data`: Sets up two global pointers, performs conditional checks on hardware status, and if certain bits are set, manipulates several longwords using swap operations and calls another routine.
- `build_huffman_nodes`: Iterates through a loop to copy bytes from a source table to a destination structure, and then performs a second loop that calls two other routines and uses a table to perform further data copying and comparisons.
- `parse_bit_table_2`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `frag_and_sub_bge_bsr_lsr_rts_2`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `process_animation_data`: Performs several loops to read bytes from a source buffer, calls another routine to perform calculations, and writes processed 16-bit and 8-bit values into a destination buffer at various offsets.
- `frag_moveq_lsl_move_dbra_rts_2`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `build_huffman_tree_nodes_2`: Iterates over a buffer to match bytes against a running value, writing masks, shifted values, and node properties into a destination array to build a tree structure.
- `update_random_seed`: Updates a random seed value using bitwise operations and multiplication, then returns the result of a calculation based on that seed.
- `initialize_dma`: Sets up DMA configuration and interrupt handling by writing to custom hardware registers and calling initialization routines.
- `update_sprite_positions`: Calculates sprite positions using table lookups and updates their coordinates in a structure, while also managing a counter and performing conditional operations based on a status flag.
- `handle_input_state`: Processes keyboard input state by reading from hardware registers and updating global variables based on bit operations and shifts.
- `check_tile_conditions`: Sets offset 422 of the structure in a5 to zero and calculates an offset into a table at a fixed address using values from offsets 70 and 74.
- `evaluate_offset_conditions`: Sets offset 422 of the structure in a5 to zero and calculates an offset into a table at a fixed address using values from offsets 70 and 74.
- `check_collision_and_update`: Checks for collision between two byte values from different tables and updates global variables based on the result.
- `update_entity_position`: Calculates a table index using values from offsets 70 and 74 of a structure, reads a byte from a table at that index, and updates position and state variables based on bit flags in the read byte.
- `initialize_entity_100`: Sets a global variable to 256, calls another routine twice, and then invokes a library function with a parameter of 3.
- `initialize_entity_200`: Sets a global variable to 512, calls another routine twice, and then invokes a library function with a parameter of 3.
- `initialize_entity_400`: Sets a global variable to 1024, calls another routine twice, and then invokes a library function with a parameter of 3.
- `initialize_entity_100_offset`: Sets a global variable to 256, calls another routine twice, and then invokes a library function with a parameter of 3.
- `initialize_entity_200_offset`: Sets a global variable to 512, calls another routine twice, and then invokes a library function with a parameter of 3.
- `set_global_value_and_call`: Writes the value 1024 to a global variable at offset 606, then calls a routine and passes the value 3 to another routine.
- `update_structure_values`: Updates specific values in a data structure including a 32-bit field at offset 606 and performs arithmetic operations on word-sized fields at offsets 70 and 74 before calling another routine.
- `set_background_flag_and_call`: Sets a long word value at a specific offset in a structure and then calls a routine with a constant value in a register.
- `set_global_value_and_call_2`: Sets a 32-bit value at a specific offset in a structure to 1024, then calls another routine, followed by a library function with a parameter of 3.
- `initialize_structure`: Checks a word in a global variable and branches if zero or negative; otherwise calculates an offset using a multiplication, initializes a structure with zeros and specific values, and copies data from a table into the structure.
- `check_collision_and_update_score`: Checks collision flags at multiple grid positions relative to object coordinates, updates a global score counter when collisions occur, and invokes a library function with a constant parameter.
- `handle_collision_response`: Processes collision detection results by checking specific bit flags in tile data and updating object state variables based on those checks.
- `check_collision`: Tests if an object overlaps with a block, updates collision data and triggers a response when overlap is detected.
- `check_collision_2`: Tests if two game objects are close enough to collide, and if so, updates their state and triggers a visual effect.
- `check_tile_flags`: Reads tile data using coordinates from a structure, checks specific bits in the data, and updates flags in the same structure.
- `check_tile_conditions_2`: Reads tile data from a table using coordinates from a structure, checks specific bits in the data, and updates flags in the same structure based on the results.
- `check_tile_conditions_3`: Reads tile data from a table using coordinates from a structure, checks specific bits in the read byte, and updates flags in the same structure based on the bit test results.
- `search_table_for_byte_2`: Calculates an initial offset into a table at a fixed address and enters a loop that runs up to five times.
- `scan_table_for_bit_2`: Calculates an offset into a table at a fixed address using values from offsets 70 and 74 and enters a loop that runs up to five times.
- `initialize_object_position`: Calculates and sets object position coordinates by performing arithmetic operations on input values, then stores the computed result in a structure.
- `initialize_entity_structure_2`: Checks a global variable, and if it meets certain conditions, initializes a structure by copying data from another structure, calling initialize_object_structure, initialize_object_structure_2, and copy_entity_data.
- `initialize_object_structure`: Iterates through a list of structures in a global table, initializing a new structure by copying data from a source table and an input structure, then calls another routine.
- `initialize_object_structure_2`: Iterates through a table of structures, and if a structure is uninitialized, populates it with data from a source table and a secondary data table based on a calculated offset, then calls another routine.
- `copy_entity_data`: Initializes a structure by copying data from a table and an entity list, then calls another routine.
- `copy_table_data`: Checks if a 16-bit value at offset 76 of the structure in a3 is not 65535; if so, it multiplies that value by 34, uses it as an offset into a table at a fixed address, and copies a series of 16-bit and 32-bit words from that table into the structure in a2, finally setting offset 174 of the structure in a2 to one.
- `populate_object_data`: Initializes a structure by copying data from a table and setting default values, then conditionally calls other routines based on flags and counters.
- `update_bcd_values`: Performs four binary-coded decimal adjustments on byte values located at specific offsets in a structure, updating them through successive additions.
- `initialize_entity_from_table`: Calculates a bounding box from a source structure, searches a global table for an available entry, and if a valid entry is found within the bounds, initializes it by copying data from a source table.
- `initialize_object_structure_3`: Iterates through a global table of structures, initializes a new structure by copying data from a source table and an input structure, then calls another routine.
- `initialize_entity`: Scans a table of structures for an uninitialized entry, populates it with data from a source table and secondary data based on a calculated offset, then calls another routine to process the initialized structure.
- `initialize_entity_structure`: Iterates through a linked list of structures, initializing each structure by copying data from a lookup table and an entity list, then calls another routine.
- `copy_vertex_data_from_table`: Copies multiple word-sized values from a lookup table into a structure when a specific short value at offset 76 of the structure in a3 is not -1, and sets a byte at offset 174 of the structure in a2 to 1.
- `frag_move_moveq_rts`: Short code fragment that copies 0 to the memory at an offset from a4, then copies the memory at an offset from a0 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_addq_move_cmp_bgt_moveq_rts`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a0 to d0, then compares d0 with the memory at an offset from a4, then branches if the comparison was greater, then copies 0 to the memory at an offset from a4 (2 times in a row), then adds 8 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_moveq_rts_2`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then copies 0 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_jsr_addq_moveq_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then calls another routine, then adds 4 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_lea_tst_beq_bmi_bra`: Short code fragment that loads the address of a fixed memory address into a2, then tests the memory at an offset from a2, then branches if the last result was zero, then branches if the last result was negative, then loads the address of the memory at an offset from a2 into a2, then jumps to another point in the code.
- `initialize_complex_structure`: Calculates an offset using a word from offset 6 of the structure in a0 multiplied by 78 and adds it to a value from a table at offset 536 of a5, then populates a large structure in a2 with various values from a0 and the calculated table location, and finally increments a long value at offset 76 of the structure in a4 by 8.
- `frag_move_cmp_bne_addi_moveq_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with the memory at an offset from a4, then branches if the last result was not zero, then copies 0 to the memory at an offset from a4 (2 times in a row), then adds 12 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `calculate_scaled_differences`: Increments a 16-bit value at offset 80 of the structure in a4, updates a 16-bit value at offset 54 of the structure in a4 using values from a0 and a mask, calculates two 32-bit values by multiplying table entries by values from a0 and subtracting them, and stores the results in offsets 10 and 14 of the structure in a4.
- `frag_move_addq_moveq_rts`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then copies 0 to the memory at an offset from a4, then adds 6 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_movea_moveq_rts`: Short code fragment that copies 0 to the memory at an offset from a4, then copies the memory at an offset from a4 to a2, then copies 0 to the memory at an offset from a2, then loads 0 into d7, then returns.
- `frag_move_cmp_beq_addi_moveq_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d0, then compares d1 with an indexed entry from a4, then branches if the last result was zero, then adds 10 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_moveq_rts_3`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then copies 0 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_cmp_bne_addi_moveq_rts_2`: Short code fragment that copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d0, then compares d1 with an indexed entry from a4, then branches if the last result was not zero, then adds 10 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_moveq_rts_4`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then copies 0 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_cmp_blt_addi_moveq_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d0, then compares d1 with an indexed entry from a4, then branches if the comparison was less, then adds 10 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_moveq_rts_5`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then copies 0 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_cmp_bgt_addi_moveq_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then copies the memory at an offset from a0 to d0, then compares d1 with an indexed entry from a4, then branches if the comparison was greater, then adds 10 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_moveq_rts_6`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a4, then copies 0 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `frag_move_addq_moveq_rts_2`: Short code fragment that copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to an indexed entry from a4, then adds 6 to the memory at an offset from a4, then loads 1 into d7, then returns.
- `check_bitmask_in_table`: If a 32-bit value at offset 14 of the structure in a4 is non-negative, it calculates an index using values from a4 and a5, then loops through a table starting at a constant address to perform a bitwise OR of bytes from a second table into a register; if the resulting bit 0 is set, it sets the 32-bit value at offset 14 of the structure in a4 to 65536.
- `update_collision_and_tile_data`: Checks bit 6 of a byte from a table using coordinates from a structure, and if set, decrements a value at offset 6.
- `process_audio_buffer`: Checks a long value at offset 14 of a structure in a4; if non-negative, it calculates an index using values from a4 and a5, iterates through a table to bitwise-OR bytes into d3, and if bit 3 of d3 is set and certain conditions in a5 are met, updates multiple fields in a5 and calls another routine.
- `check_pixel_collision`: Iterates through two loops to read bytes from a table using calculated offsets and bitwise ORs them into a value at offset 134 of a structure in a4.
- `generate_interpolated_coordinates`: Calculates a series of coordinate pairs using values from two lookup tables and performs arithmetic involving division and bit shifts, then stores these pairs into a destination buffer pointed to by a structure in a5.
- `update_sprite_positions_2`: Updates sprite position coordinates and velocity values based on movement parameters, then stores transformed data into a vertex buffer for rendering.
- `check_collision_and_update_2`: Performs collision detection using position and dimension checks, updates vertical velocity and flags based on the result, then returns.
- `update_object_properties`: Updates fields in structures pointed to by offsets 156, 160 and 164 of a structure in a0.
- `update_collision_state`: Updates collision-related flags and coordinates for a structure, then checks and modifies state variables based on conditional logic involving structure offsets and global counters.
- `validate_and_update_structure`: Compares sums of values from two structures and, if a condition is met, updates several fields in a third structure and modifies a pointer in another structure.
- `set_positive_flag`: Checks a long value at offset 14 of a structure in a4; if negative, it calculates an index using values from a4 and a5, iterates through a table to bitwise-OR bytes into d3, and if bit 0 of d3 is set, it sets the long value at offset 14 of the structure in a4 to a fixed address.
- `execute_jump_and_copy`: Performs a jump to the address in a3, followed by instructions that copy data from a source to a destination and perform bitwise and arithmetic operations.
- `frag_move_bra`: Short code fragment that copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d6 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 63 to the memory at an offset from a6, then copies d4 to the memory at an offset from a6, then jumps to another point in the code.
- `update_status_and_dispatch_table_entry`: Modifies a bit in the CIAA peripheral register using a byte from a register, iterates through a structure to compare and store values, and performs a jump to an address retrieved from a table based on a calculated index.
- `frag_move_sub_cmpi_bpl_bra`: Short code fragment that copies the memory at an offset from a0 to d2, then subtracts d2 from the memory at an offset from a0, then compares the memory at an offset from a0 with 113, then branches if the last result was not negative, then copies 113 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a4, then jumps to another point in the code.
- `update_object_properties_and_dispatch`: Updates values in a structure based on calculations involving offsets and bitwise operations, then calls another routine to handle specific data updates.
- `update_hardware_tables_and_loop`: Clears three words at negative offsets of a6 and calls another routine, then checks a bit in the CIAA_PRA register.
- `process_conditional_loop`: Loads an address into a0, calls two routines, and then enters a loop that decrements d2 while performing various comparisons and calls to other routines, eventually updating values at offsets -12 and -10 of a structure in a6.
- `execute_iterative_logic`: Calculates an offset using a multiplication, calls several routines, and enters a loop that decrements a value at offset -8 of a6 until it reaches 11, while performing various conditional checks and updates to a5 and a6.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `split_word_into_bytes`: Calls another routine and then decomposes a 16-bit value into its high and low bytes, storing the low byte in register d1 and the high byte in register d0, while also populating d2 and d3 with the low and high bytes respectively before comparing the high byte to 255 and returning.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `process_bitmask_table`: Performs a loop 127 times, where each iteration reads a longword from a source pointer and another from a second pointer offset by 512, applies a bitmask, performs an addition and an OR operation, and stores the result in a destination pointer.
- `configure_dma_registers`: Writes several values to custom hardware registers at offset a fixed address, sets a destination address from a0 into a register at offset 32, and modifies d0 before writing it twice to offset 36.
- `check_interrupt_status`: Calls another routine, tests bit 1 of a register at offset 31 of the custom hardware, and depending on the result, either calls another routine or writes specific values to registers at offsets a fixed address and a fixed address.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `perform_table_lookup`: Saves d2 and d3 to the stack, calls another routine, performs a table lookup using a0, and enters a loop that decrements d2 while calling other routines based on the results.
- `check_joystick_status`: Saves d2 to the stack, checks bit 4 of a fixed memory address, and if set, enters a loop that calls another routine 85 times before clearing a word at an offset from a program counter relative address.
- `modify_control_register`: Saves d0 to the stack, calls another routine, and then conditionally clears bits 0 and 1 of d0 before writing the result to a fixed hardware register address and restoring d0.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `modify_control_register_via_table`: Reads a word from a stack offset, fetches a byte from a fixed address, and performs bitwise operations and arithmetic on it.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Chuck II - Son of Chuck (1993)(Core Design)(Disk 2 of 2).adf:blocks 1300-1648 (bytes 665600-844288)#unpacked (raw code file, load address unknown)

- `initialize_dma_channels`: Sets up DMA channel configurations by writing specific values to custom hardware registers including COP1LCH, COPJMP1, DMACON, and INTENA. Configures multiple memory addresses and performs several subroutine calls to prepare for graphics operations.
- `format_hex_string`: Copies a block of 40 bytes from one location to another and then converts a long value into a two-character hexadecimal representation stored in a table.
- `validate_and_decompress_huffman`: Validates a magic signature and performs Huffman decompression by traversing a tree structure to reconstruct bytes from a bitstream.
- `parse_bit_table`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `frag_add_lsr_swap_addq_move_rol_sub_mov`: Short code fragment that adds d1 to d7, then shifts d6 right by d7, then swaps the halves of d6, then adds 4 to a3, then copies the memory just below a3 (moving a3 down) to d6, then rotates d6 left by 8, then copies the memory just below a3 (moving a3 down) to d6, then swaps the halves of d6, then subtracts d7 from d1, then loads 16 into d7, then subtracts d1 from d7, then returns.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `build_huffman_tree_nodes`: Iterates over a buffer to match bytes against a running value, writing masks, shifted values, and node properties into a destination array to build a tree structure.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 47 to d7, then calls another routine, then returns.
- `compare_and_copy_bytes`: Compares bytes from two memory locations and copies matching values while advancing pointers through a loop until reaching a termination marker.
- `initialize_data_table`: Populates a series of memory locations with specific long and word constants, then calls another routine before returning via an exception.
- `initialize_structure_values`: Sets four 16-bit words at offsets 96, 98, 96, and 98 of a structure in a6 to 32767, copies a 32-bit constant to a table via a loop that runs 7 times, and disables interrupts.
- `frag_move_btst_beq_rts_bsr_bra`: Short code fragment that copies 32 to the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then returns, then calls another routine (4 times in a row), then jumps to another point in the code.
- `update_object_tables_and_wait`: Updates two structure entries by storing a pointer and a value, then performs a series of data copies between tables using a routine that takes a counter in d7, and finally waits for bit 7 of a CIAA register to clear before updating the first structure entry again.
- `frag_moveq_bsr_dbra_move_rts`: Short code fragment that loads 5 into d7, then loads 2 into d6, then calls another routine, then loops back while counting down d6, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (4 times in a row), then loops back while counting down d7, then returns.
- `copy_quad_word_table_entries`: Calls another routine within a nested loop structure to process data, then copies four consecutive 16-bit words from a source table into a destination structure at offsets 2, 6, 10, and 14.
- `copy_quad_word_table_entries_2`: Calls another routine within a nested loop structure to process data, then copies four consecutive 16-bit words from a source table into a destination structure at offsets 2, 6, 10, and 14.
- `copy_data_blocks_2`: Copies word-sized data from a source table to multiple destination structures using nested loops.
- `configure_graphics_operations`: Prepares graphics hardware by setting up memory addresses and calling multiple routines to configure display parameters.
- `initialize_asset_tables`: Calls several routines to initialize data, sets values in a structure at offset 128 of a6, and performs a loop that updates a structure in a5 based on a pointer comparison.
- `initialize_data_structures`: Sets several fields in a structure in a6, calls a routine in a loop 64 times, and then calls another routine if a specific bit is set in a byte at offset 4 of a structure in a6.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d7, then returns.
- `copy_data_blocks_twelve`: Executes a nested loop that calls another routine and then copies sixteen consecutive words from a source table to two different destination tables.
- `copy_data_to_structures`: Calls another routine, then copies 15 words from a source table to three different destination structures using a loop that runs 15 times.
- `copy_data_to_structures_offset`: Calls another routine, copies 15 words from a source table to three destination structures, and decrements the source pointer by 56 before returning.
- `copy_data_to_structures_short`: Calls another routine, copies 14 words from a source table to two destination structures using a loop that runs 14 times.
- `copy_data_to_structures_long_offset`: Calls another routine, copies 14 words from a source table to two destination structures, and decrements the source pointer by 80 before returning.
- `copy_and_update_values`: Copies six 16-bit words from a source table to a destination structure, then performs a loop that writes a 32-bit value and its incremented version into a global structure twice.
- `copy_update_and_offset`: Copies six 16-bit words from a source table to a destination structure, performs a loop that writes a 32-bit value and its incremented version into a global structure twice, and decrements the source pointer by 32.
- `initialize_asset_table`: Copies word values from a table into global memory locations, calls a Huffman decompression routine, and then processes a loop to populate a structure with calculated offsets and values based on a byte-stream and a secondary data block.
- `populate_nested_tables`: Copies four bytes from a pointer in a0 to specific global locations, performs a loop to write 16-bit values derived from a 32-bit integer into a table, and then executes a nested loop that writes 32-bit values into a structure in a6 based on byte values from a table.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 0 into d0, then loads 0 into d7, then jumps to another point in the code.
- `update_structure_from_table`: Checks bit 6 of a byte at offset 2 of a structure in a6, then performs a nested loop to write 32-bit values into a structure in a6 using data from a table and an offset derived from byte values.
- `process_data_table_entries`: Decrements a byte in a structure and, if it reaches zero, iterates through a data table to perform memory copies based on encoded byte values.
- `copy_data_blocks`: Calculates an offset by multiplying a byte from a0 by 48, then copies 20 words from that offset in a table into two separate destination tables using a loop that runs 6 times.
- `copy_data_blocks_offset`: Calculates an offset by multiplying a byte from a0 by 48, then copies 20 words from that offset in a table into two separate destination tables starting at different offsets using a loop that runs 6 times.
- `update_entity_state_and_table`: Swaps two 32-bit values in a structure, populates a table with incrementing values using a loop, and updates several global byte values based on a calculated index.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_addq_move_cmp_bcs_clr_tst_beq_bsr`: Short code fragment that adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_audio_channels`: Loads four different addresses into a5 and four different addresses into a6, then calls another routine four times before performing a branch.
- `update_audio_channel_registers`: Calculates a value by fetching a byte from a table, performing bitwise shifts and adding a constant, then clears a 16-bit global variable and calls another routine four times to update the four audio channel registers using different hardware addresses and data sources.
- `update_dma_and_structure_offsets_2`: Updates a structure in a6 by performing a table lookup to copy multiple values from a data source, then modifies the DMA controller register and updates specific offsets within the structure based on bit tests and constant comparisons.
- `update_audio_parameters`: Runs two loops to set audio register values from a table, modifies a global value, and performs several conditional checks and arithmetic operations on global variables and table data.
- `process_table_index`: Calls another routine, checks a word at offset 2 of a6, and branches to various routines based on a nibble extracted from offset 2, or performs arithmetic and table lookups to update a word at offset 16 of a6 and a word at offset 6 of a5.
- `lookup_and_compare_value`: Saves a0 to the stack, performs a multiplication and table lookup, and updates offsets 24 and 22 of a6 based on comparisons between the looked-up value and a value from a6.
- `calculate_table_index`: Checks a value at offset 24 of a6, performs arithmetic and table lookups using a6 and a5, and calls another routine if certain conditions are met.
- `update_structured_data`: Performs multiple table lookups and arithmetic operations using values from a6 to update various offsets in a6 and a5, including several conditional branches and calls to other routines.
- `dispatch_structured_data_byte`: Calls another routine, then checks a byte at offset 2 of a structure in a6 against several constants to branch to different routines, or performs bitwise operations to update a byte at offset 3 of the structure, a byte at offset 30 of the structure, or a byte at offset 31 of the structure using the CIAA_PRA register.
- `update_dma_and_structure_offsets`: Updates a structure in a6 by extracting a nibble from offset 3, then performs a loop that writes values to the DMA controller register and updates several pointers and words in a structure pointed to by a5.
- `update_list_pointer`: Uses a byte from a stack offset to index into a table, adds a value to a stack offset, and if a bit is set, updates a pointer in a structure and modifies a byte at that pointer's location via a loop.
