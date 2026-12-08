# Game 5487 (Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05487). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4870359 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 155 of 155 named (0 author symbols), 155 of 155 described (53 by rule, 62 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1178 of 1178 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 2048 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2929 of 2929 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2006783 |
| code | 14208 |
| data | 2849368 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf:bootblock | 1 | 57 | 2 |
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf:bootblock | 1 | 57 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 456 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1813 | 113 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 545 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |
| Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: AmigaDOS)
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 118 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 642 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 417 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006]/Speedball 2 - Brutal Deluxe v0.01 (1991-03-13)(Konami)(US)[2006].ipf#adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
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
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `update_hardware_configuration`: Updates several fields in a structure and modifies hardware registers related to interrupts and DMA based on conditional logic.
- `frag_lea_bsr_2`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `check_and_decrement_counter_field`: Tests a longword at offset 58 of the structure in a4 and branches if zero.
- `process_state_transitions`: Manages complex state changes within a structure by updating various word and byte fields based on comparisons with a table of values.
- `initialize_audio_structures`: Sets bit 1 of CIAA PRA, enables DMA and interrupts via DMACON and INTENA, sets ADKCON to 255, then copies a block of 276 longwords from a source table into a destination area using a loop.
- `initialize_data_structure`: Clears a block of memory, updates several fields within a structure using pointers and offsets, and modifies DMA and interrupt enable registers.
- `update_team_state_counters`: Loops three times over team structures, writing DMA control and interrupt enable/request registers from each structure's fields, processing command bytes from a pointer via a jump table, resetting animation state counters, then iterating two teams to decrement effect timers and accumulate horizontal and vertical velocity deltas into the current team before updating position offsets masked to 6 bits.
- `frag_move_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a4 to a2, then copies a2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_mulu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies the memory at a6 to d1, then multiplies d0 by d1 (unsigned), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_divu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies 750 to d1, then divides d1 by d0 (unsigned), then copies d1 to the memory at a6, then jumps to another point in the code.
- `multiply_byte_counts_by_width`: Reads two bytes sequentially from the buffer in a2: the first as a loop count (minus one) and the second as an increment value.
- `clear_player_state_fields`: Clears bit 2 of the status byte at offset 138 of the structure in a4, then copies fourteen signed bytes from a data table (indexed by multiplying a byte from a2 by fifteen) into consecutive word slots starting at offset 94 of the structure.
- `frag_move_bra_3`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_or_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then merges d0 into the memory at an offset from a4, then jumps to another point in the code.
- `reset_team_state_and_copy_fields`: Stores d0 into offset 62 of the structure in a4, clears a byte in a global table indexed by the word at offset 146 of that structure, zeroes the longword at offset 54 and the word at offset 46, copies words from offsets 6, 6 and 2 of the structure into offsets 154, 156 and 150 of the structure in a5, then branches to another routine.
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
- `initialize_team_from_definition`: Reads a team index byte from the stream in a2, multiplies it by 14, and uses the result as an offset into a global table to copy three words to offsets 36, 38, and 40 of the structure in a4.
- `assign_global_pointer`: Assigns one of three different constant addresses to a pointer located at offset 16 of a structure in a4 based on the value of d0.
- `frag_move_add_movea_adda_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_moveq_movea_move_addq_dbra_rts`: Short code fragment that loads 2 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `frag_moveq_movea_move_addq_dbra_rts_2`: Short code fragment that loads 1 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `double_word_pair_value`: Loads a 32-bit value from a global variable, shifts it left by one bit with carry propagation across the two halves using swap and addx instructions, stores the doubled result back to the same location, and writes the low word of the original to a second global variable.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `frag_movem_move_cmp_beq_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then restores saved registers from the stack, then returns.
- `handle_cop1_interrupt`: Checks bit 5 of the interrupt request register; if set, increments a global frame counter and a 32-bit tick counter, then compares the frame counter against two table entries to select a value written to the COP1JIT low byte register.
- `update_joystick_status`: Reads input from joystick and mouse hardware registers and updates a global variable with a masked version of the input.
- `decode_joystick_word_to_direction_bits`: Takes a joystick word in d0 and sets direction bits in d1 for up, down, left and right by testing bit patterns and an xor of shifted copies.
- `copy_and_mask_word_entries`: Calls another routine, then loads three pointers from global variables into a2, a3, and a4.
- `copy_and_store_masked_words`: Loops over a count in d0, reading a word from the source buffer in a0 and copying it to the destination in a1, then applies a series of masks (low 4 bits, bits 4-7, bits 8-11) with OR operations to produce a combined masked value, stores that masked word at offset 6 of three separate structures pointed to by a2, a3, and a4, advancing each structure pointer by the stride in d1 each iteration.
- `initialize_pointers_and_fill_table`: Masks a global word with 65520, stores three address constants into global variables, then calls an initialization routine three times with different parameters (d5 loaded from globals, a2 pointing to each stored address).
- `initialize_structure_fields`: Stores byte values from registers d1, d2, and d3 at specific offsets (155, 143, 163, 167) within the structure in a2, writes the constant 45 at offset 216, then runs two loops of 4 iterations each that write pairs of words from a 32-bit value in d5 into memory at offsets 170 and 222 of the structure, incrementing the source value by 8778 between entries.
- `frag_move_rts_3`: Short code fragment that copies 484 to a fixed memory address, then copies 93398 to a fixed memory address, then copies 94062 to a fixed memory address, then copies 94726 to a fixed memory address, then returns.
- `initialize_dma_and_coprocessor`: Clears a global variable, then calls an initialization routine three times with different sets of source, template, and destination pointers loaded from global variables.
- `initialize_structures_from_template`: Fills five longs with a value incremented by 8778 each step, copies 83 longs from a template table to two output buffers, then loops four times copying word pairs and high/low halves of a global value into interleaved structures, and writes three sentinel longs at the end.
- `frag_movem_move_bsr_ori_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d7, then copies 16383 to a fixed memory address, then calls another routine, then merges 32776 into d7, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then returns.
- `poll_joystick_fire_buttons`: Reads INTENAR from the custom chip, masks with bit 3, and writes the result back to INTREQ. Then reads a byte from CIAA_PRA at address a fixed address offset 3072, tests bit 4 and branches if set, then tests bit 3 and branches if set, otherwise restores registers and returns via RTE.
- `store_word_at_indexed_offsets`: Doubles the index in d1, then if the value in d0 is non-negative, stores it at offset 178 plus the doubled index in chip RAM and also writes it at offset 6 of seven different structures loaded from global pointer variables, each indexed by four times the original d1; finally returns the word read back from the chip RAM location.
- `clear_and_save_global_counters`: Tests two global longword variables for non-negative values; if the first is non-negative it copies it to another global, sets the first to -1, and stores it into a third global; if the second is non-negative it sets it to -1 and copies it to yet another global, effectively resetting both counters while preserving their old values elsewhere.
- `validate_identifier_and_call_handler`: Clears a global longword at an absolute address, then checks whether it contains the ASCII identifier 'CA19' followed by '90' at offset 4; if either check fails it branches to a failure path.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `check_global_signature_match`: Saves registers d1-d7 and a0-a6 on the stack, copies the incoming d0 into d7, clears a global long variable to zero, then calls another routine.
- `validate_identifier_and_return_flag`: Clears two global longs, calls another routine, and branches to a different routine if it returns nonzero.
- `copy_field_data_and_clear_globals`: Loads a pointer from a global word into d0 then a1, sets d0 to 0 and d3 to 2, moves values from d6 and d7 into d2 and d1, calls another routine via an absolute address, then clears two global longs at fixed addresses and returns the result in d0.
- `frag_movem_lea_moveq_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 622 to d1, then copies 1 to d2, then loads 0 into d3, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `convert_and_copy_field_data`: Takes a direction value in d0, a source offset in d1, and a count in d2; divides the offset by 11 to get row and column indices, optionally doubles the column for a second orientation, then calls helper routines to fetch and process data.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `process_dma_validation_loop`: Runs a fixed loop of four iterations, clearing a small block of fields and calling helper routines to validate and repack a 32-bit result.
- `init_and_poll_view`: Initializes a buffer by clearing two words and then, if a specific byte matches a value, calls another routine.
- `initialize_view_tile_data`: Loops 11 times, writing the constant a fixed address at offset 1028 from a base pointer, then calls three sub-routines to process each tile row before advancing the pointer by 16 bytes and incrementing a color parameter by 256.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_and_update_coordinates`: Calls a helper routine and checks if d1 matches a value at offset -18 of a6, then verifies that d2 and d3 are less than 11 before decrementing d3 and storing the result along with a computed difference into offsets -12 and -10.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_entity_collision_checks`: Loops over entities indexed by a counter from a frame context, computing each entity's position by multiplying its index by 1088 and adding it to a base pointer.
- `process_movement_with_collision_checks`: Loads a pointer at offset 64 from a5 into a0 with 1024 in d1 and calls a routine, saving the result.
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
- `dispatch_resource_by_pointer_match`: Copies the value in a6 to d0 and pushes a default error string address onto the stack.
- `parse_ilbm_and_decode_body`: Parses an IFF FORM/BMHD/CMAP/BODY structure: copies BMHD chunk data into a header buffer, decodes CMAP 12-bit color entries into a word array, then iterates over 200 rows and up to a column count from the header, decoding each row's run-length-encoded pixel data into a destination buffer indexed by row times 42 plus a per-column offset from a pointer table.
- `decode_and_copy_byte_stream`: Reads bytes from a source buffer in a0 and interprets them as run-length encoding: positive bytes specify a literal copy count of that many bytes from source to destination, negative bytes (except -128) specify a repeat count with the next byte as the fill value, and -128 decrements a remaining counter.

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

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
