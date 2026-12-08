# Game 5509 (Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05509). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (917078 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 144 of 144 named (0 author symbols), 144 of 144 described (41 by rule, 45 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1342 of 1342 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2746 of 2746 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4921 |
| code | 11942 |
| data | 899599 |
| padding | 616 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf:bootblock | 1 | 70 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 461 | 19 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1853 | 106 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf bytes 1024-2048 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 131 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 898 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 312 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf: bytes 1024-2048 look like code no run loaded: recovered position-independently (load address unknown)
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf: 1 logged loads cover 1024 bytes of the image
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad]/Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf: blocks 7-1759 (bytes 3584-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.47)
- 1 never-loaded region(s), 1024 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Speedball 2 - Brutal Deluxe v1.00 (1991-01-07)(Image Works)[cr DC][f Galahad].adf:bootblock

- `boot_load_and_trap`: Writes the value 2 to offset 28 of the address in a1, branches forward past intermediate instructions, then copies a1 into a4, loads a pointer from absolute address 4 into a6, loads an address from offset 80 relative to the program counter into a0, stores that address at absolute location 128, and executes a software trap.
- `load_and_jump_to_loaded_code`: Disables DMA channels via DMACON, sets background color to zero, then attempts to load code into memory using two Exec functions (library offsets -198 and -120).
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 24584 to a fixed memory address, then copies 20081 to a fixed memory address, then copies 1919 to a fixed memory address, then copies 24606 to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_scan_table`: Calls several initialization subroutines to populate data tables and copy blocks.
- `initialize_game_data_tables`: Performs a series of large memory block copies to populate various data structures and tables from source locations to destination offsets, calling helper routines between each copy.
- `copy_data_to_global_offset`: Checks a global variable; if non-zero it copies 25077 longwords from a source derived by subtracting an offset from a global base pointer to a fixed destination, then copies 3558 longwords from another source to a destination computed by adding the global variable to a base address.
- `process_conditional_data`: Checks a global variable; if non-zero it copies 22176 longwords from a source derived by subtracting an offset from a global base pointer to a fixed destination.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `copy_two_data_blocks`: Tests a global byte flag; if non-zero it copies 14960 longwords from a source derived by subtracting an offset from a global base pointer to a fixed destination, then copies 2695 longwords from another source to a destination computed by adding the global variable to a base address.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bmi_movea_jsr_tst_bne_nop_rts`: Short code fragment that copies a3 to d0, then copies d0 to a fixed memory address, then branches if the last result was negative, then copies a fixed memory address to d0, then copies a4 to a0, then calls another routine, then tests d0, then branches if the last result was not zero, then pauses for one no-operation step, then returns.
- `assign_constant_sequence`: Stores a constant value into a global word, loads a large constant into d6, then computes three values by repeatedly subtracting 43890 from an address and stores them into consecutive global longwords.
- `populate_scaled_table_2`: Adds a constant to d6, then divides zero by 10 and stores the byte result at a fixed address.
- `populate_scaled_table`: Fills a table with values calculated by multiplying an incrementing index by a constant, repeating this process several times.
- `tiny_addq_addq_rts`: Small routine of 3 instructions that adds 2 to a7, then adds 2 to (a7), then returns.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 18 into d7, then jumps to another point in the code.
- `average_structure_fields`: Iterates through a list of structure pointers loaded from a table, reading word fields at offsets 54 and 56, summing them, shifting right by one, masking to clear bit 0, and storing the result at offset 50.
- `nested_loop_with_calls`: Stores 254 into a global byte, then runs an outer loop of 15 iterations containing an inner loop of 32 iterations.
- `process_bit_depth_table`: Runs an outer loop of 15 iterations containing an inner loop of 32 iterations that reads word values from a table indexed by a5 and d5.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 254 to a fixed memory address, then returns.
- `execute_infinite_loop`: Contains an infinite loop that repeatedly performs bitwise operations and calls other routines without ever returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `poll_interrupt_status`: Checks bits 7, 8, 9, and 10 of a 16-bit word at offset 30 of the hardware registers in a0; if bit 10 is set, it checks various bits in a structure at offset 40 and 41 of the hardware registers and calls another routine if corresponding bits are set, then returns from interrupt.
- `update_table_entry`: Calculates an offset into a table based on the value in d0, updates a byte at that offset, and either performs a series of conditional data merges or inserts a new entry into a list.
- `update_coordinate_data`: Updates 32-bit values and 16-bit values in various memory locations based on conditional checks of a structure.
- `frag_tst_bne_movem_lea_movea_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a0 to a5, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `update_hardware_configuration`: Updates several fields in a structure and modifies hardware registers related to interrupts and DMA based on conditional logic.
- `frag_lea_bsr_2`: Short code fragment that loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4, then calls another routine, then loads the address of a fixed memory address into a4.
- `check_and_decrement_counter`: Tests a longword at offset 3a of the structure in a4; if zero it branches away.
- `process_state_transitions`: Manages complex state changes within a structure by updating various word and byte fields based on comparisons with a table of values.
- `initialize_audio_structures`: Clears several memory blocks, sets bit 1 of a CIA register, and populates four distinct audio control structures with hardware register pointers, volume, period, and channel settings.
- `initialize_data_structure`: Clears a block of memory, updates several fields within a structure using pointers and offsets, and modifies DMA and interrupt enable registers.
- `process_team_state_structures`: Iterates over three team structures, updating DMA and interrupt control registers from each structure's fields, processing a command stream via a jump table for special actions, decrementing countdown timers, accumulating movement deltas into offset 134 and 136 of the first structure, and computing final position values at offsets 44 and 72 before advancing to the next team structure.
- `frag_move_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a4 to a2, then copies a2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_mulu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies the memory at a6 to d1, then multiplies d0 by d1 (unsigned), then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_divu_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies 750 to d1, then divides d1 by d0 (unsigned), then copies d1 to the memory at a6, then jumps to another point in the code.
- `accumulate_byte_sum_scaled`: Reads a count byte from the stream in a2, then loops that many times accumulating post-incremented bytes into d2.
- `reset_team_state_fields`: Clears specific bits of a status byte at offset 138 of the structure in a4, reads a command byte from the stream pointed to by a2, multiplies it by 15 to index into a data table, and copies 14 word-sized entries from that table into consecutive fields starting at offset 94 of the structure.
- `frag_move_bra_3`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then jumps to another point in the code.
- `frag_move_or_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then merges d0 into the memory at an offset from a4, then jumps to another point in the code.
- `reset_team_state_and_sync_display`: Stores a value from d0 into offset 62 of the structure in a4, clears a byte in a table at index 146 of that structure, zeroes the longword at offset 54, copies three word fields (offsets 6, 6, and 2) to offsets 154, 156, and 150 of the structure in a5, clears the word at offset 46, then branches to the main team state processing loop.
- `frag_move_add_movea_adda_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then copies a2 to the memory just below a3 (moving a3 down), then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at a3 (advancing a3) to a2, then jumps to another point in the code.
- `frag_move_beq_ext_add_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then sign-extends d0, then adds d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then sign-extends d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_beq_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was zero, then copies a2 to the memory just below a3 (moving a3 down), then copies d0 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies d0 to the memory just below a3 (moving a3 down) (2 times in a row), then jumps to another point in the code.
- `frag_tst_beq_movea_subq_bne_move_bra`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then copies the memory at an offset from a3 to a2, then subtracts 1 from the memory at a3, then branches if the last result was not zero, then copies d0 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 6 to a3, then jumps to another point in the code.
- `frag_move_asl_addi_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then shifts d0 left by 3, then adds 81076 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `load_team_entry_from_command_stream`: Reads a one-byte team index from the command stream pointed to by a2, multiplies it by 14 to form an offset into a global table, and copies three words from that entry into offsets 36, 38 and 40 of the structure in a4.
- `assign_global_pointer`: Assigns one of three different constant addresses to a pointer located at offset 16 of a structure in a4 based on the value of d0.
- `frag_move_add_movea_adda_bra_2`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then adds d0 to d0 (2 times in a row), then copies a fixed memory address to a0, then adds an address to a0, then copies an indexed entry from a0 to a2, then adds an address to a2, then jumps to another point in the code.
- `frag_moveq_movea_move_addq_dbra_rts`: Short code fragment that loads 2 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `frag_moveq_movea_move_addq_dbra_rts_2`: Short code fragment that loads 1 into d0, then copies a4 to a1, then copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `double_packed_word_pair`: Loads two 32-bit values from a global location, shifts the combined 64-bit value left by one bit using add-with-carry twice with swaps between passes, stores the doubled result back to the same location, and writes the low word of the original high half to a separate global variable.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `initialize_hardware_registers`: Disables interrupts, writes the value 56 to eight consecutive memory locations starting at offset 0 of the custom chip address space, and writes 32767 to three specific hardware registers.
- `frag_jsr_rts`: Short code fragment that calls another routine (5 times in a row), then returns.
- `install_interrupt_handler_vectors`: Loops writing a routine address into successive slots in a jump table starting at offset 4, adjusting for gaps at offsets 40 and 104, then stores a pointer to a data block and sets two global function pointers.
- `execute_trap`: Executes a system trap instruction and returns the contents of registers D0 and D1.
- `frag_movem_move_cmp_beq_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then restores saved registers from the stack, then returns.
- `handle_coprocessor_interrupt_request`: XORs a global variable with constant a fixed address, then tests bit 5 of the Custom interrupt-request register.
- `update_joystick_status`: Reads input from joystick and mouse hardware registers and updates a global variable with a masked version of the input.
- `decode_joystick_word_to_direction_bits`: Takes a joystick word in d0 and sets direction bits in d1 for up, down, left and right by testing bit patterns and an xor of shifted copies.
- `copy_and_mask_word_entries`: Calls another routine, then loads three pointers from global variables and sets up a count of 32 and a stride of 4.
- `copy_words_with_nibble_mask`: Loops over a count in d0, reading a 16-bit word from the buffer in a0 and copying it unchanged to the destination in a1.
- `initialize_pointers_and_fill_table`: Clears the low nibble of a global word variable, stores three code addresses into consecutive global variables, then calls another routine three times with different parameter sets (d1=0, d2=56, d3=2 and varying source pointers).
- `write_structure_bytes_and_word_pairs`: Stores bytes from registers d1, d2, and d3 into specific offsets (155, 143, 163, 167) of the structure in a2, writes constant 45 to offset 216, then runs two loops of four iterations each that write pairs of 16-bit words derived from a long value in d5 into memory at offsets 170 and 222 respectively, incrementing the source value by 8778 between iterations.
- `set_global_variables`: Loads immediate 16-bit and 32-bit values into several global variables located at fixed offsets.
- `initialize_dma_and_coprocessor`: Clears a global variable, loads values from memory locations into registers, sets up pointers to various data structures, calls another routine three times with different parameters, and configures custom hardware registers including COP1LCH, COPJMP1, and DMACON.
- `populate_display_data_buffers`: Loops four times storing values from d7 into a table at a0 with increments of 8778, then copies three pointers into a control block.
- `frag_movem_move_bsr_ori_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d7, then copies 16383 to a fixed memory address, then calls another routine, then merges 32776 into d7, then copies d7 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then returns.
- `handle_disk_drive_interrupt`: Reads INTENAR, masks with bit 3, and acknowledges by writing to INTREQ. It then reads the CIA-A interrupt control register; if neither bit 4 nor bit 3 is set it returns from exception immediately.
- `write_indexed_word_to_structures`: Doubles the index in d1, tests whether the value in d0 is non-negative, and if so stores it at offset 168 of a local table indexed by the doubled d1.
- `transfer_and_reset_global_values`: Tests two global longwords for non-negative sign.
- `validate_header_and_dispatch`: Saves registers, clears a global buffer, then checks whether it contains the ASCII signature 'CA19' followed by '90'. If the check fails it returns; if it passes it computes an offset from d7 (doubled twice), reads two 16-bit values from the buffer at that offset, and calls another routine via a pointer loaded from a global.
- `clear_global_check_signature`: Saves registers d1-d7 and a0-a6 on the stack, saves d0 into d7, clears a global longword at an absolute address, then calls another routine.
- `validate_header_and_check_result`: Clears two consecutive global longwords, then calls another routine.
- `compute_scaled_division_and_clear_globals`: Loads a pointer from a global variable into d0 and copies it to a1, sets d0 to 0, d3 to 2, and moves d6 and d7 into d2 and d1 respectively.
- `frag_movem_lea_moveq_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 622 to d1, then copies 1 to d2, then loads 0 into d3, then copies a fixed memory address to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `compute_scaled_division_result`: Divides an input value by 11 to get quotient and remainder, stores them in local variables, then iteratively processes chunks of size 11 calling helper routines to validate and advance through the data.
- `process_dma_validation_loop`: Runs a fixed loop of four iterations, clearing a small block of fields and calling helper routines to validate and repack a 32-bit result.
- `init_and_poll_view`: Initializes a buffer by clearing two words and then, if a specific byte matches a value, calls another routine.
- `initialize_repeated_block_pattern`: Loops 11 times, each iteration writing the constant a fixed address at an offset from a pointer in a0, then calls three helper routines to process the block.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_object_slot_with_validation`: Loops over object slots indexed by a counter at offset -8 from a6, computing each slot's address by multiplying the index by 1088 and adding to a base pointer.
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
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry_2`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `dispatch_bitmap_decompression_by_type`: Compares the value in a6 against two global pointers at offsets a fixed address and a fixed address to identify the bitmap type.
- `decompress_bmhd_chunk_data`: Parses a FORM/BMHD/AMP chunk header, copying the BMHD payload into a metadata buffer and decoding packed 12-bit pixel words from the AMP sub-chunk into a word output buffer.
- `decompress_byte_run_data`: Reads a signed byte count from a source buffer pointed to by a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_complex_conditional_logic`: This routine performs a series of conditional checks on a global variable and executes another routine twice before entering a loop.
- `load_and_process_data_tables`: Loads a data address into a4, copies the graphics library base from a global into a6, then calls several subroutines in sequence: one to validate state, one indirect call through a global pointer, one to clear memory at a fixed address, and one to copy data.
- `initialize_table_entry_pointers`: Loads ten different table addresses into a4 in sequence, calling a helper routine after each load to process the pointed-to data.
- `conditionally_process_sixteen_tables`: Checks a global byte against the value 64 and tests bit 7 of another global byte; if either condition is true it returns immediately.
- `initialize_tables_from_addresses`: Loads seven different absolute addresses into a4 in sequence, calling a helper routine after each load to process the table at that address.
- `run_variable_loop`: Verifies a global variable's status and then executes a subroutine twice followed by a loop that runs for a fixed number of iterations.
- `frag_lea_movea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies a fixed memory address to a6, then calls another routine, then loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `validate_and_update_global_variable`: Performs conditional checks on a global variable based on specific bit patterns and values, returning early if certain conditions are met.
- `process_string_buffer_characters`: Iterates through a null-terminated buffer pointed to by a4, reading bytes and checking hardware flags in global variables.
- `execute_indirect_routine`: This routine calls another routine using a pointer stored in a register.
- `merge_data_into_tables`: It iterates through a source table and merges five 16-bit values into specific offsets of a destination table using bitwise operations.
- `copy_data_to_tables`: It iterates through a source table and copies five 16-bit values into specific offsets of a destination table.
- `copy_data_from_tables`: It iterates through a source table and copies five 16-bit values from specific offsets of a destination table into the source.
- `clear_memory_block`: It clears a large block of memory by writing zero to successive 32-bit words in a loop.
- `search_and_update_disk_state`: Saves registers, then loops from 31 down to 0 calling a library function with value 65535 and comparing results against entries in a table indexed by the loop counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (addq.l) and then falls through into the code that follows, with no return of its own.
