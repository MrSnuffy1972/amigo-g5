# Game 5487 (Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05487). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4867713 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 154 of 154 named (0 author symbols), 154 of 154 described (52 by rule, 59 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1218 of 1218 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2048 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2933 of 2933 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2004277 |
| code | 14236 |
| data | 2849200 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf:bootblock | 1 | 57 | 2 |
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf:bootblock | 1 | 57 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 456 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 677 | 42 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 11 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1130 | 70 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 545 | 18 |
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: AmigaDOS)
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 118 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 401 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk04): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 241 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 457 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-rs-m1500-unpk04) and runtime segment an address): both forms recovered; writer: runtime segment an address (play-rs-m1500-unpk04) +2, runtime segment an address +8
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf: 1 logged loads cover 1024 bytes of the image
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf: blocks 7-1759 (bytes 3584-901120) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.52)
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf: 1 logged loads cover 1024 bytes of the image
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf: blocks 7-1759 (bytes 3584-901120) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.52)
- 2 never-loaded region(s), 2048 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf:bootblock

- `boot_load_and_trap`: Copies register a1 to a4, loads the Kickstart jump table address from absolute location 4 into a6, reads the vertical horizontal position register at a fixed address into a0 and stores it at absolute address 36, then loads a program address via PC-relative lea into a0, stores it at absolute address 128, and executes a software trap.
- `load_chip_and_bpl_programs`: Disables DMA via DMACON and clears the background color, then attempts to load a binary program of a fixed address bytes at chip address a fixed address; if that fails, tries an alternative load at a fixed address with size a fixed address and sets a mode flag accordingly.

### Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf:bootblock

- `boot_load_and_trap_2`: Copies register a1 to a4, loads the Kickstart jump table address from absolute location 4 into a6, reads the vertical horizontal position register at a fixed address into a0 and stores it at absolute address 36, then loads a program address via PC-relative lea into a0, stores it at absolute address 128, and executes a software trap.
- `load_chip_then_fast_program`: Disables DMA via DMACON, clears COLOR00 and a global byte flag, then attempts to allocate chip memory of an address bytes; if that fails it tries fast memory of an address bytes, setting the global flag to 1 or 2 accordingly.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_table_entries`: Updates table entries by checking conditions and clearing specific values in a memory region, then performs conditional operations based on a global variable state.
- `copy_memory_blocks_2`: Copies multiple memory blocks sequentially using loop counters and pointer arithmetic, then stores a byte value to a global variable before returning.
- `copy_memory_blocks`: Copies two memory blocks sequentially using loop counters and pointer arithmetic, then calls another routine twice before returning.
- `copy_global_data`: Copies data from a global table to another location in memory based on a condition check with a global variable.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_memory_segments`: Copies memory segments with different loop counts and pointer offsets, then calls another routine twice before returning.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bmi_movea_jsr_tst_bne_nop_rts`: Short code fragment that copies a3 to d0, then copies d0 to a fixed memory address, then branches if the last result was negative, then copies a fixed memory address to d0, then copies a4 to a0, then calls another routine, then tests d0, then branches if the last result was not zero, then pauses for one no-operation step, then returns.
- `initialize_global_values`: Initializes several global variables with specific constant values and performs a function call to clear and save counters.
- `fill_tables_with_calculations`: Fills two tables with calculated values using division and multiplication operations, then copies data from another table using indexed addressing.
- `populate_table_entries`: Populates a table with calculated word values using multiplication, then stores the address of another routine in a global variable.
- `tiny_addq_addq_rts`: Small routine of 3 instructions that adds 2 to a7, then adds 2 to (a7), then returns.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 18 into d7, then jumps to another point in the code.
- `adjust_values_by_shift`: Adjusts word values at specific offsets by adding adjacent values, shifting right by one bit, masking with 65534, and storing back.
- `process_bit_operations`: Processes bit operations on word values using masks and shifts, stores results in memory locations, and calls another routine multiple times.
- `perform_bitwise_calculations`: Performs bitwise calculations on word values with multiple masking and shifting operations, stores results, and calls another routine multiple times.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 254 to a fixed memory address, then returns.
- `update_bitfield_status`: Updates a bitfield status word in a global variable and performs bitwise operations on word values using masks and shifts, storing results in memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `poll_interrupt_status`: Checks bits 7, 8, 9, and 10 of a 16-bit word at offset 30 of the hardware registers in a0; if bit 10 is set, it checks various bits in a structure at offset 40 and 41 of the hardware registers and calls another routine if corresponding bits are set, then returns from interrupt.
- `update_table_entry`: Calculates an offset into a table based on the value in d0, updates a byte at that offset, and either performs a series of conditional data merges or inserts a new entry into a list.
- `update_coordinate_data`: Updates 32-bit values and 16-bit values in various memory locations based on conditional checks of a structure.
- `frag_tst_bne_movem_lea_movea_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a0 to a5, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then does the same 2 steps again (2 more times), then loads the address of a fixed memory address into a4.
- `update_hardware_configuration`: Updates several fields in a structure and modifies hardware registers related to interrupts and DMA based on conditional logic.
- `frag_lea_bsr_2`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then does the same 2 steps again (2 more times), then loads the address of a fixed memory address into a4.
- `decrement_counter_check_zero`: Tests a long at offset 58 of the structure in a4, exiting early if zero.
- `process_state_transitions`: Manages complex state changes within a structure by updating various word and byte fields based on comparisons with a table of values.
- `initialize_audio_structures`: Clears DMA control, sets interrupt enables and audio DMA control, then copies a block of 275 longwords from one memory location to another using a loop.
- `initialize_data_structure`: Clears a block of memory, updates several fields within a structure using pointers and offsets, and modifies DMA and interrupt enable registers.
- `update_game_state_and_hardware`: Updates hardware registers for interrupts and DMA while managing state counters and structure fields.
- `frag_move_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a4 to a2, then copies a2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_mulu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies the memory at a6 to d1, then multiplies d0 by d1 (unsigned), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_divu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies 750 to d1, then divides d1 by d0 (unsigned), then copies d1 to the memory at a6, then jumps to another point in the code.
- `accumulate_byte_array_product`: Reads a count byte from the buffer pointed to by a2, then loops that many times accumulating successive bytes into d2.
- `initialize_team_match_state`: Clears specific bits of a status byte at offset 138 of the structure in a4, reads a team index byte from the buffer in a2 and multiplies it by 15 to locate a data table entry, then copies 14 word-sized values from that table into consecutive offsets starting at offset 94 of the structure.
- `frag_move_bra_3`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_or_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then merges d0 into the memory at an offset from a4, then jumps to another point in the code.
- `reset_match_state_and_sync_display`: Stores a value from d0 into offset 62 of the structure in a4, clears a byte in a secondary table indexed by the word at offset 146, zeroes a long at offset 54 and a word at offset 46, copies words from offsets 2 and 6 of the a4 structure into offsets 150, 154 and 156 of the structure in a5, then branches to shared display-update code.
- `frag_move_add_movea_adda_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies a2 to the memory just below a3 (moving a3 down), then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at a3 (advancing a3) to a2, then jumps to another point in the code.
- `frag_move_beq_ext_add_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then sign-extends d0, then adds d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_beq_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then copies a2 to the memory just below a3 (moving a3 down), then copies d0 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies d0 to the memory just below a3 (moving a3 down) (2 times in a row), then jumps to another point in the code.
- `frag_tst_beq_movea_subq_bne_move_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then copies the memory at an offset from a3 to a2, then subtracts 1 from the memory at a3, then branches if the last result was not zero, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 6 to a3, then jumps to another point in the code.
- `frag_move_asl_addi_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then shifts d0 left by 3, then adds 81012 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `load_entity_from_data_table`: Reads a byte index from the stream in a2, multiplies it by fourteen, and uses that offset into a global data table to load three words and two longwords into fields at offsets thirty-six through forty-four of the structure in a4.
- `assign_global_pointer`: Assigns one of three different constant addresses to a pointer located at offset 16 of a structure in a4 based on the value of d0.
- `frag_move_add_movea_adda_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_moveq_movea_move_addq_dbra_rts`: Short code fragment that loads 2 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `frag_moveq_movea_move_addq_dbra_rts_2`: Short code fragment that loads 1 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `perform_arithmetic_operations`: Saves two registers on the stack, loads data from a memory location, performs several arithmetic operations including shifts and additions, stores the results back to memory locations, and then restores the saved registers before returning.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `increment_counters_check_blitter`: Adds four to a global variable, XORs another global with a constant, raises the interrupt priority to 9, and tests bit 5 of the custom interrupt request register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_coprocessor_interrupt`: XORs a global variable with a constant, then checks bit 5 of the custom interrupt request register.
- `update_joystick_status`: Reads input from joystick and mouse hardware registers and updates a global variable with a masked version of the input.
- `decode_joystick_word_to_direction_bits`: Takes a joystick word in d0 and sets direction bits in d1 for up, down, left and right by testing bit patterns and an xor of shifted copies.
- `copy_masked_word_arrays`: Saves registers, calls an external routine at a fixed address, then loads three pointer globals into a2, a3, and a4.
- `copy_words_with_masked_stores`: Loops over a count in d0, copying each word from the source buffer in a0 to the destination in a1.
- `initialize_pointers_and_fill_table`: Clears the low nibble of a global word, stores three address constants into global variables, then calls another routine three times with different source data and destination structures.
- `initialize_structure_bytes_and_word_pairs`: Stores byte values from registers d1, d2, and d3 into specific offsets within the structure in a2, writes the constant 45 to offset 216, then runs two loops of four iterations each that store pairs of words (high and low halves of a 32-bit value) at stride-4 intervals starting at offsets 170 and 222 respectively, incrementing the source value by 8778 between entries.
- `frag_move_rts_3`: Short code fragment that copies 484 to a fixed memory address, then copies 93398 to a fixed memory address, then copies 94062 to a fixed memory address, then copies 94726 to a fixed memory address, then returns.
- `setup_coprocessor_and_dma_channels`: Saves all registers, clears a global variable, then calls another routine three times with different source pointers, destination structures, and output buffers.
- `process_data_and_update_pointers`: Copies data from one memory location to multiple locations, performs a loop that copies word values from a table to two pointers, and then writes specific values to memory locations.
- `frag_movem_move_bsr_ori_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d7, then copies 16383 to a fixed memory address, then calls another routine, then merges 32776 into d7, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then returns.
- `handle_disk_drive_interrupt`: Clears interrupt request bit 3, then reads CIAA peripheral data at offset 3328.
- `store_word_across_structures`: Doubles the index in d1 and checks if the value in d0 is non-negative.
- `consume_pending_request_values`: Tests a global long variable; if non-negative it copies its value to another global, sets the original to negative one, and also stores it into a third global.
- `load_sprite_block_by_index`: Saves registers, clears a global variable, then checks that the global contains the ASCII identifier 'CA19' followed by '90'. If the check passes, it doubles d0 twice to compute an offset of index times 4, adds it to the base plus 16, reads two words into d1 and d2, zeroes d3, loads a graphics library base from offset 174 in chip memory, and calls a sprite data processing routine.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `validate_magic_header_bytes`: Saves registers d1 through d7 and a0 through a6, clears a global variable to zero, calls another routine, then loads the address of that global into a1.
- `validate_ca19_header_and_call`: Clears two global variables at fixed addresses, then calls a helper routine.
- `process_sprite_with_fixed_type`: Loads the graphics library base from offset 174 in chip memory into d0 and copies it to a1, sets d0 to 0, d3 to 2, moves d6 into d2 and d7 into d1, then calls a sprite processing routine at a fixed address.
- `frag_movem_lea_moveq_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 622 to d1, then copies 1 to d2, then loads 0 into d3, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `process_sprite_data_blocks`: Saves registers, sets bit 15 of d3, and stores parameters (d0 through d3, a0, a1) into a stack frame.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `process_dma_validation_loop`: Runs a fixed loop of four iterations, clearing a small block of fields and calling helper routines to validate and repack a 32-bit result.
- `init_and_poll_view`: Initializes a buffer by clearing two words and then, if a specific byte matches a value, calls another routine.
- `initialize_park_view_blocks`: Loops 11 times, each iteration writing the constant value a fixed address at offset 1028 from a base pointer, then calling helper routines to update flags and compute values.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_and_store_boundary_values`: Calls a helper routine and checks that d1 matches a word at offset -18 from a6, that d2 is less than 11, and that d3 is at most 11.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_object_slot_with_bounds_check`: Computes an object pointer by indexing into a table at offset -24 from a6 using a counter at offset -8 multiplied by 1088, then adds 1024.
- `check_and_advance_object_counter`: Calls a helper with offset 64 from a5 and a count of 1024, saves the result on the stack, then calls another helper at offset 56 from a5.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_pattern`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry_2`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `dispatch_iff_body_decode`: Loads a resource pointer from register a6 into d0, pushes it along with one of three string pointers selected by comparing two global variables against d0, then pushes a fixed buffer address and the value in a5 before calling a subroutine that parses an IFF container for BMHD, CAMAP, and BODY chunks and decodes them.
- `decode_iff_ham_body_chunks`: Parses an IFF FORM container by scanning for BMHD, CAMAP, and BODY chunks: copies the BMHD header bytes into a metadata buffer, decodes packed 12-bit HAM pixel pairs from the CAMAP chunk into a word output buffer, then iterates over 200 rows using a row-offset table to run-length-decode the BODY chunk data into per-row destination buffers.
- `decode_run_length_byte_stream`: Reads bytes from a source pointer in a0 and decodes run-length data into a destination in a1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_and_process_data`: Updates global variables based on input data and processes conditional logic to modify table entries, ultimately checking a calculated value against a table entry before returning.
- `calculate_scaled_value`: Performs division operations using registers d0, d2, and d3 to calculate a scaled value and returns the result in d0.
- `update_global_and_execute`: Updates a global variable with specific byte values, calls multiple routines, and performs bit flag operations on a global memory location before returning.
- `frag_lea_movea_jsr_bsr`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `initialize_and_loop`: Initializes multiple registers and address pointers, then executes a loop that iterates twelve times while calling other routines.
- `process_data_blocks`: Loads specific memory addresses into a4 register and calls another routine with each address, repeating this sequence seven times total.
- `check_and_execute_loop`: Checks specific conditions in global variables before executing a subroutine twice and entering a loop that calls another routine sixteen times.
- `load_and_execute`: Loads addresses from a table and passes them to another routine, executing it a variable number of times based on a global variable's value.
- `validate_and_run_loop`: Validates global variable contents and executes a subroutine twice before entering a loop that calls another routine fifteen times.
- `frag_lea_movea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `check_and_branch`: Tests multiple bit flags in global variables and branches based on their states, updating a flag variable with the value 251 before returning.
- `process_string_data`: Iterates through a buffer, performing conditional indirect calls and data merging based on the contents of the buffer and a global variable.
- `execute_indirect_routine`: Calls another routine using a pointer stored in a register, with setup and cleanup of multiple data registers and address registers.
- `merge_data_into_tables`: Iterates through a source table and merges five 16-bit values into specific offsets of a destination table using bitwise operations.
- `copy_data_to_tables`: Iterates through a source table and copies five 16-bit values into specific offsets of a destination table.
- `copy_data_from_tables`: Iterates through a source table and copies five 16-bit values from specific offsets of a destination table into the source.
- `clear_memory_block`: Clears a large block of memory by writing zero to successive 32-bit words in a loop, processing 32-bit chunks per iteration.
- `process_bit_operations_2`: Performs bit flag testing and conditional operations on global variables, with multiple subroutine calls and memory updates based on comparison results.
