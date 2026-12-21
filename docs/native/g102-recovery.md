# Game 102 (PinballIllusions v2.2 AGA 0710): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00102). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3368000 top-level bytes in 58 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 30 of 30 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 606 of 606 named (8 author symbols), 606 of 606 described (432 by rule, 145 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2188 of 2188 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5545 of 5556 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 181336 |
| code | 18538 |
| data | 3168052 |
| padding | 74 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| PinballIllusionsAGA.slave | 1 | 1249 | 102 |
| Pinball | 2 | 543 | 11 |
| lowlevel.library | 1 | 1620 | 102 |
| nonvolatile.library | 1 | 997 | 68 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 52 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 15 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 77 | 77 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 80 | 80 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 32 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 130 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 490 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 163 | 11 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |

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
- 17 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/intro.bin: 11 executed PCs whose RAM was overwritten before any snapshot match its bytes 2528-2624: recovered as a unit run at an address
- 924 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 24 first-run image unit(s) in 2 version group(s); 4926 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table001.bin: looks code-like by opcode density but its bytes are proven data: UNITFIX: file Table001.bin (732534 bytes) proven by fmtread packed: fmtread fmtread-47 whole file proven: TSL! Imploder container: 9 table entries (0 memory-only), 9 Imploder chunks each with unpacked field == table length, chunks tile from the table end to the file
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table002.bin: looks code-like by opcode density but its bytes are proven data: UNITFIX: file Table002.bin (753788 bytes) proven by fmtread packed: fmtread fmtread-47 whole file proven: TSL! Imploder container: 9 table entries (0 memory-only), 9 Imploder chunks each with unpacked field == table length, chunks tile from the table end to the file
- PinballIllusions_v2.2_AGA_0710/PinballIllusionsAGA/data/Table003.bin: looks code-like by opcode density but its bytes are proven data: UNITFIX: file Table003.bin (757888 bytes) proven by fmtread packed: fmtread fmtread-47 whole file proven: TSL! Imploder container: 8 table entries (0 memory-only), 8 Imploder chunks each with unpacked field == table length, chunks tile from the table end to the file

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### PinballIllusionsAGA.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `install_fragment_and_dispatch`: Stores the incoming pointer in a0 into a global variable and copies it into a5, then stores a fragment address into another global.
- `frag_andi_rts`: Short code fragment that masks a fixed memory address with 254, then returns.
- `frag_movea_rts`: Short code fragment that copies an address to a3, then returns.
- `derive_a0_and_a4_from_pc_relative_pointer`: Loads a longword from a pc-relative location into a0, adds an address to a0, copies a0 into a4, and adds an address to a4 before returning.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_tst_movem_rte`: Short code fragment that tests a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `clear_bit4_and_store_word_flag`: Clears bit 4 of the byte at offset 455 in a1, writes d4 to a fixed memory word through a pc-relative address, sets a following global variable byte to 255, and returns.
- `store_pointer_and_copy_field_to_flag_area`: Writes d2 to offset 460 of a0, copies the longword at offset 54 of a1 to offset 132 of a0, stores the low word of d2 and the flag byte to fixed memory, copies that longword to another fixed location, adds 4 to the return address on the stack, and returns.
- `store_field_at_offset_50_and_flag`: Writes d2 to offset 460 of a0, copies the longword at offset 50 of a1 to offset 132 of a0, stores the low word of d2 and a flag byte to fixed memory, copies that longword to another fixed location, adds 4 to the return address on the stack, and returns.
- `frag_bclr_move_lea_st_movea_addq_rts`: Short code fragment that clears bit 13 of d4, then copies d4 to the memory at an offset from a0, then copies a0 to d0, then loads the address of a location in the code into a0, then copies d4 to the memory at a0, then sets the memory at an offset from a0 to all ones, then copies d0 to a0, then adds 2 to the top of the stack, then returns.
- `frag_move_rts_8`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_tst_beq_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then tests a location in the code, then branches if the last result was zero, then copies a location in the code to a fixed memory address, then tests a location in the code, then branches if the last result was zero, then copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_cmpi_beq_bset_bra`: Short code fragment that copies a fixed memory address to d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then sets bit 12 of d0, then jumps to another point in the code.
- `return_constant_15`: Returns the constant an address in d0 to the caller without any other effect.
- `call_library_vector_888`: Library stub: loads a library base from a global variable and calls the library function at offset minus 888 of that base, returning its result to the caller.
- `decrement_and_extend`: Decrements a long word in a register by one, sets a byte conditionally based on the result, then extends the byte to a long word before returning.
- `calculate_and_store_value`: Performs arithmetic operations on data from a memory location, including multiplication, addition, division, and bit manipulation, then stores the final result in another memory location.
- `initialize_dos_library_2`: Initializes a DOS library structure by clearing memory at a location, setting specific values including a string identifier, and handling conditional branches based on data validation.
- `validate_and_copy_data`: Validates data based on a comparison with a constant value, then copies data from one memory location to another using a lookup table and pointer arithmetic.
- `frag_move_btst_bne_bra`: Short code fragment that copies a location in the code to d0, then tests bit d1 of d0, then branches if the last result was not zero, then copies 28 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_and_validate_disk_data`: Copies data from a fixed location to another memory area, performs character manipulation by adding a constant value to a byte, and handles string operations.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `toggle_bit7_at_a3_offset`: Inverts bit 7 of the byte at offset 97 in the structure addressed by a3, and sets d0 to all ones if the old bit was clear, otherwise zero.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 20 to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_addi_rts_3`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `update_and_process_flags`: Updates flags in a structure and processes a counter value, calling another routine multiple times while modifying data in memory locations.
- `toggle_bit_and_advance_counter`: Reads a byte from offset 99 of the structure in a3, uses it as a bit index to clear a bit in a global variable at offset 841, then sets bit 1 of the byte at offset 96 in a3.
- `initialize_and_setup_system`: Initializes system structures and sets up memory management by allocating resources, configuring hardware registers, and establishing system components using library calls.
- `open_dos_library_and_call_vectors`: Opens the library named by a global string through the exec open-library function, then calls two function vectors of the returned library base, one of which is at a negative offset of 612 and the other at a negative offset of 84.
- `allocate_and_enqueue_whdload_structures`: Allocates two memory blocks with AllocMem, fills in tags and pointers, opens expansion.library, sets up a jump table and enqueues a message on the whdload device list.
- `frag_lea_jsr_movea_jmp`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a0, then copies the memory at an offset from a0 to a0, then jumps to the address in a0.
- `initialize_dos_library`: Initializes a DOS library handle by opening the library, setting up a message port, waiting for messages, and processing task-related data from received messages.
- `frag_bsr_move_lsr_bne_bra`: Short code fragment that calls allocate_and_setup_structure, then copies d7 to d0, then calls frag_move_lsl_rts, then copies d7 to d1, then copies the memory at an offset from a4 to d2, then calls frag_move_lsl_rts_2, then shifts d0 right by 2, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_move_moveq_bra`: Short code fragment that calls allocate_and_setup_structure_2, then copies d7 to d0, then calls frag_move_lsl_rts, then loads 255 into d0, then jumps to another point in the code.
- `allocate_and_initialize_entry`: Calls two helper fragments, then allocates memory with type -2 using a structure pointer from d7.
- `frag_move_bsr_moveq_not_bra`: Short code fragment that copies d7 to d0, then calls allocate_and_setup_structure_2, then loads 0 into d0, then loads 39 into d1, then inverts d1, then jumps to another point in the code.
- `copy_string_to_allocated_block`: Calls a library function at offset -198 in a6 to allocate memory for a string whose length is stored before the source pointer in d7.
- `frag_movea_move_jsr_moveq_bra`: Short code fragment that copies d2 to a1, then copies the memory at a1 to d0, then calls another routine, then loads 0 into d0, then loads 103 into d1, then jumps to another point in the code.
- `initialize_and_process_structure`: Initializes a data structure by copying values from multiple sources, performs memory operations on the structure, and calls library functions for further processing.
- `copy_table_entries_to_buffer`: Calls two helper fragments to obtain a source pointer; if the pointer is null it branches away.
- `frag_bsr_movea_jsr_lea_bra`: Short code fragment that calls initialize_dos_library, then copies d7 to a0, then calls another routine, then copies d7 to a1, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_string_and_allocate_memory_2`: Processes string data by parsing characters, calculating buffer sizes, allocating memory through library calls, and copying character sequences.
- `copy_path_segment_to_stack_buffer`: Scans a null-terminated string pointed to by offset 4 of the structure in d7 for the last forward-slash character.
- `update_and_validate_values_2`: Updates numerical values in a data structure based on comparisons with other values, validates results through multiple conditional checks, and performs character-by-character comparison between two memory regions.
- `update_and_validate_values`: Updates numerical values in a data structure based on comparisons with other values, validates results through multiple conditional checks, and calls library functions to manage memory allocation.
- `copy_bytes_from_stream_source`: Reads a stream descriptor from offset 20 of the structure in a4, computes available bytes as the value at offset 148 minus the current position at offset 20, and clamps the requested count from offset 28 to that maximum.
- `copy_bytes_to_ring_buffer`: Advances a global counter at offset 20 of the structure pointed to by a4 plus 20, updating a high-water mark at offset 148 if exceeded.
- `frag_move_movea_jsr_bra_2`: Short code fragment that copies d6 to d0, then copies d7 to d1, then copies the memory at an offset from a0 to a0, then copies d5 to a1, then calls another routine, then copies the memory at an offset from a4 to d0, then jumps to another point in the code.
- `manage_memory_and_process_data`: Manages memory allocation and data processing through multiple library calls, handles conditional logic for different data states, and performs arithmetic operations on memory addresses.
- `allocate_and_store_result_pointer`: Calls an allocation routine with values from d7 and stores the returned pointer at offset 36 of the structure in d7 on success, or branches to another handler on failure; sets d0 to -1 before branching to a shared exit path.
- `process_string_and_free_memory`: Calls two helper fragments to prepare arguments, then calls a routine that processes a string and allocates memory.
- `read_structure_and_dispatch_call`: Loads a pointer from offset 20 of a4 and reads fields at offsets 252, 256, and 260 of the pointed structure; if the field at offset 256 is nonzero it calls through offset 56 of the base structure, then calls another routine with the value from offset 20 of a4 before branching to a shared exit.
- `frag_movea_move_beq_bmi_add_bra`: Short code fragment that copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to d2, then copies the memory at an offset from a4 to d1, then branches if the last result was zero, then branches if the last result was negative, then adds the memory at an offset from a0 to d2, then jumps to another point in the code.
- `frag_add_cmp_bhi_move_bra`: Short code fragment that adds the memory at an offset from a0 to d2, then compares d2 with the memory at an offset from a0, then branches if the comparison was higher (unsigned), then copies the memory at an offset from a0 to d0, then copies d2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_moveq_not_bra_2`: Short code fragment that loads 255 into d0, then loads 36 into d1, then inverts d1, then jumps to another point in the code.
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
- `patch_interrupt_vector_handlers`: Saves all data and address registers, reads the Exec base from supervisor memory, then repeatedly computes negative offsets from that base to locate interrupt vector slots, saves each original handler longword into a global table, and overwrites the slot with a replacement handler address; after patching seven slots it tail-branches to another routine.
- `frag_cmpi_beq_bra`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts`: Short code fragment that copies a location in the code to the stack, then returns.
- `frag_cmpi_beq_bra_2`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_beq_bra_3`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts_3`: Short code fragment that copies a location in the code to the stack, then returns.
- `frag_cmpi_beq_bra_4`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_beq_bra_5`: Short code fragment that compares the memory at an offset from a1 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_9`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_rts_5`: Short code fragment that copies a location in the code to the stack, then returns.
- `frag_move_cmpi_beq_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then compares d0 with an address, then branches if the last result was zero, then copies a location in the code to the stack, then returns.
- `return_constant_10`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_move_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 to d0, then compares d0 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_moveq_movem_move_cmpi_bne_bsr_bra`: Short code fragment that loads 0 into d0, then saves registers on the stack, then copies a1 to d2, then copies d0 to d3, then compares the memory at a1 with an address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `check_free_tag_and_call`: Saves registers d2-d3 on the stack, copies a1 into d2 and d0 into d3, then compares the longword at (a1) against the ASCII tag for 'free'. If the tag matches, it saves all remaining registers, calls another routine, restores them, and branches forward; otherwise it pushes a return address and a global value onto the stack before returning.
- `frag_tst_bne_pea_move_addq_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then tests d0, then branches if the last result was not zero, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_move_cmp_beq_bne_moveq_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a1, then branches if the last result was zero, then copies a location in the code to d0, then compares d0 with a1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `fill_memory_pattern`: Obtains a pointer from another routine, writes a fixed word pattern and a routine address into a memory region, then writes a different byte pattern into a second region and returns a combined pointer and size.
- `return_constant_11`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `push_a6_offset_and_error_vector`: Exchanges d0 with a6, subtracts d0 from the stack pointer, subtracts six more from the stack, pushes the longword at offset minus four from a6, pushes address ten, then pushes the longword from the program-counter-relative table and returns.
- `load_game_from_disc`: Clears a global longword, calls the Exec supervisor vector to set up the environment, opens dos.library via OldOpenLibrary using a filename string, then twice calls a helper to open additional libraries and populate vectors.
- `frag_move_clr_movea_bra`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then clears the memory at a0, then copies the memory at an offset from a7 to a0, then copies an address to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_bsr_jmp`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies an address to the memory at an offset from a0, then calls frag_move_addi_rts, then jumps to another point in the code.
- `frag_move_clr_movea_bra_2`: Short code fragment that copies the memory at a0 to the memory at an offset from a5, then clears the memory at a0, then copies the memory at an offset from a7 to a0, then copies an address to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_bsr_jmp_2`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies an address to the memory at an offset from a0, then calls frag_move_addi_rts, then jumps to another point in the code.
- `frag_lea_move_bsr_jmp_3`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies an address to the memory at an offset from a0, then calls frag_move_addi_rts, then jumps to another point in the code.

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
- `increment_and_return_a6`: Library code that increments a 16-bit value at offset 32 in a6 by one, copies a6 into d0, and returns.
- `frag_subq_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then loads 0 into d0, then returns.
- `manage_display_state`: Manages display state by checking a condition, performing graphics operations, and updating status flags based on the results of those operations.
- `update_display_state`: Clears bit 0 of a status byte at offset 109, conditionally sets bit 3 based on the previous value, and performs conditional calls to library functions based on bit states.
- `update_structure_byte_via_callback`: Writes a byte from register d1 into a structure at offset 52, then calls a function via a pointer found at offset 52 of a base structure and handles the result.
- `frag_movea_moveq_move_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then returns.
- `tiny_addq_moveq_rts`: Small routine of 3 instructions that adds 1 to (a1), then loads 0 into d0, then returns.
- `frag_tst_bne_subq_bpl_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a5, then branches if the last result was not negative, then jumps to another point in the code.
- `frag_addq_bne_movea_move_jsr_rts`: Short code fragment that adds 1 to the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the memory at an offset from a5, then returns.
- `decrement_and_branch`: Decrements a byte value at offset 36 of the structure in a6 and branches if the result is not zero.
- `increment_and_call_if_zero`: Increments a byte value and if it becomes zero, copies a 32-bit word from one location to another before calling a routine via a function pointer.
- `check_device_status`: Checks a signed value in a structure and calls a routine based on its sign; if positive, updates a buffer with the result of another call and performs conditional device state management.
- `build_and_post_event_record`: Library code that calls a library function, stores its result and two bytes into a structure, then branches on a check to set a word at offset 38 before calling more library functions and returning.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `allocate_memory_and_check_flags`: As library code, calls a memory allocation function at offset -48 of the utility library in a6; if successful it pushes the result onto the stack, then checks whether both flag bytes at offsets 35 and 37 of the structure in a5 have their sign bits set and whether d7 matches the value at offset 60, clearing that field to zero when both conditions hold.
- `frag_movea_move_sub_bmi_cmp_bgt_rol_jmp`: Short code fragment that copies d0 to a0, then copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then subtracts an address from d0, then branches if the last result was negative, then compares d0 with 5, then branches if the comparison was greater, then rotates d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_move_bsr_bne_bra`: Short code fragment that copies an address to d0, then calls frag_jsr_tst_bne_move_cmp_rts, then branches if the last result was not zero, then calls frag_tst_bne_subq_bpl_bra, then jumps to another point in the code.
- `frag_exg_bsr_bra`: Short code fragment that exchanges a5 and a6, then calls decrement_and_branch, then exchanges a5 and a6, then jumps to another point in the code.
- `frag_bsr_tst_beq_move_bra`: Short code fragment that calls check_device_status, then tests d0, then branches if the last result was zero, then copies an address to d0, then jumps to another point in the code.
- `frag_move_bsr_bne_bra_2`: Short code fragment that copies an address to d0, then calls frag_jsr_tst_bne_move_cmp_rts, then branches if the last result was not zero, then calls handle_input_device_operations, then jumps to another point in the code.
- `initialize_input_device_entry`: As library code, validates that d1 is at most 1, computes an entry address by multiplying d1 by 64 and adding it to offset 96 of a5, calls two library functions at offsets -564 and -570 of a6 on the sub-structure at offset 14, increments a byte at offset 12, and calls an input handler initialization routine when that byte wraps to zero.
- `frag_lea_jsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then jumps to another point in the code.
- `decrement_element_counters_and_free`: Library code that loads a constant into d0, compares d1 against 1, and if greater branches away.
- `frag_movea_bsr_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then calls handle_input_operations, then jumps to another point in the code.
- `frag_jsr_tst_bne_move_cmp_rts`: Short code fragment that calls another routine, then tests the memory at an offset from a5, then branches if the last result was not zero, then copies d7 to the memory at an offset from a5, then calls another routine, then compares d7 with the memory at an offset from a5, then returns.
- `handle_input_operations`: Processes input device operations by checking device states, managing hardware registers, and calling helper routines to configure input handlers based on device status.
- `frag_move_sub_bmi_cmp_bgt_rol_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then subtracts an address from d0, then branches if the last result was negative, then compares d0 with 5, then branches if the comparison was greater, then rotates d0 left by 1, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls frag_tst_bne_subq_bpl_bra, then calls handle_input_operations, then jumps to another point in the code.
- `frag_bsr_exg_bra`: Short code fragment that calls decrement_and_branch, then exchanges a5 and a6, then calls handle_input_operations, then exchanges a5 and a6, then jumps to another point in the code.
- `frag_cmp_bpl_eori_bsr_bra`: Short code fragment that compares d1 with 1, then branches if the last result was not negative, then exclusive-ors 1 into d1, then calls check_device_status, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls handle_input_device_operations, then calls handle_input_operations, then jumps to another point in the code.
- `frag_move_mulu_lea_addq_bne_bsr_bra`: Short code fragment that copies d1 to d0, then multiplies d1 by 64 (unsigned), then loads the address of an indexed entry from a5 into a4, then adds 1 to the memory at an offset from a4, then branches if the last result was not zero, then calls handle_input_operations, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_mulu_lea_subq_bpl_bsr_bra`: Short code fragment that copies d1 to d0, then multiplies d1 by 64 (unsigned), then loads the address of an indexed entry from a5 into a4, then subtracts 1 from the memory at an offset from a4, then branches if the last result was not negative, then copies the memory at an offset from a4 to d0, then calls handle_input_operations, then jumps to another point in the code.
- `tiny_tst_seq_rts`: Small routine of 3 instructions that tests d1, then sets d1 if the last result was zero, then returns.
- `frag_movem_movea_jsr_tst_beq_moveq_rts`: Short code fragment that saves registers on the stack, then copies a6 to a5, then copies the memory at an offset from a6 to a6, then calls another routine, then tests the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `configure_hardware_registers`: Configures hardware registers by setting specific bits in memory locations, performs system calls to initialize hardware components, and handles error conditions through bit testing.
- `frag_move_bne_moveq_rol_movea_bra`: Short code fragment that copies a6 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4, then branches if the last result was not zero, then loads 14 into d1, then rotates d1 left by 8, then copies 65742 to d0, then copies an address to a1, then jumps to another point in the code.
- `set_hardware_bit`: Sets specific bits in hardware registers using bit manipulation operations and performs system calls to configure low-level hardware components.
- `frag_tst_bne_moveq_rol_move_movea_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then loads 14 into d1, then rotates d1 left by 8, then copies 206 to d0, then copies an address to a1, then jumps to another point in the code.
- `configure_and_update_registers`: Configures hardware registers by setting and clearing bits, performs arithmetic calculations on register values, and updates memory locations with computed results.
- `frag_movem_tst_bne_moveq_rol_movea_move`: Short code fragment that saves registers on the stack, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 14 into d2, then rotates d2 left by 8, then copies 1024 to a1, then copies 65734 to d3, then copies an address to a0, then jumps to another point in the code.
- `update_timer_value`: As library code, it computes a 16-bit value from d0 scaled by a global at offset 44 of a6, clamps zero to one, writes the low and high bytes to two timer locations starting at offset 600, and modifies bits in a hardware register.
- `frag_move_beq_movea_jsr_movem_clr_rts`: Short code fragment that copies a6 to the stack, then copies a1 to the stack, then branches if the last result was zero, then copies the memory at an offset from a1 to d0, then copies the memory at an offset from a1 to a6, then calls another routine, then restores saved registers from the stack, then clears the memory at an offset from a1, then copies the top of the stack to a6, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `return_tristate_check_result`: Library code that calls a library function, then returns zero, one, or minus one depending on whether the first and second success checks succeed.
- `calculate_division_result`: Performs division calculations using values from memory locations, handling negative numbers and overflow conditions while returning the computed result.
- `frag_moveq_bra`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `compute_scaled_value`: Computes a scaled value by performing arithmetic operations on input data, handling various conditional branches based on comparison results before returning the final value.
- `handle_input_device_operations`: Manages input device operations by checking device states, allocating resources, configuring hardware registers, and handling communication with input devices through library calls.
- `handle_device_event`: As library code, increments a byte at offset 37 of a structure in a5; if it wraps to zero, opens the input device via a library call at offset -294, stores the returned handle into a sub-structure at offset 84 with type byte 4 and state byte 0, creates an input event request via calls at offsets -444, -456, and -450, then sets the state byte to 2.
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
- `initialize_joystick_reading_hardware`: Library code that saves registers, checks bit 1 of a byte at offset 109 of the library base and exits if already set.
- `process_bitmask_loop`: As library code, runs a loop over bits indexed by d0, reading words from a0 and setting or clearing bits at position d4 in a byte pointed to by a4 based on whether each bit of the mask in d1 is set; accumulates matching indices into d3, calls a delay function via offset -18 of a6, then performs bitwise transformations on d3 and a word from offset 12 of a3 to build a return value with bit 28 set.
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
- `calculate_coordinates`: Performs arithmetic calculations on data from memory locations, stores computed values in a structure, and copies data between multiple structures using a loop.
- `copy_and_iterate_structures`: Copies 48 bytes from a source buffer to a destination structure, updates a pointer at offset 40 of the destination with a value from a third structure, and then enters a loop that calls a function and copies 48 bytes of data for each iteration of a counter.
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

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_state_from_table`: Compares two 16-bit values and conditionally clears a word at offset -8 of the structure in a6, stores a constant word at offset -2, computes an address by adding a table-derived count shifted left by 2 to a base pointer and writes it to offset 518, then loads a longword from a global pointer into offset 522.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_16`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_17`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_18`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_19`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_20`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_21`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_22`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_23`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_24`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_25`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_26`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_27`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_28`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_29`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_30`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_31`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_32`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_33`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_34`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_35`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_36`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_37`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_38`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_39`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_40`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_41`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_42`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_43`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_44`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_45`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_46`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_47`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_48`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_49`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_50`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_51`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_52`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_53`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_54`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_55`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_56`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_57`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_58`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_59`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_60`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_61`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_62`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_63`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_64`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_65`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_66`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_67`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_68`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_69`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_70`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_71`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_72`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_73`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_74`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_75`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_76`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_77`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_78`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_79`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_80`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_81`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_82`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_83`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_84`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_85`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_86`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_87`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_88`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_89`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_90`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_91`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_92`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_93`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_94`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_95`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_96`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_97`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_98`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_99`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_100`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_101`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_102`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_103`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_104`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_105`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_106`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_107`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_108`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_109`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_110`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_111`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_112`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_113`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_114`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_115`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_116`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_117`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_118`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_119`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_120`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_121`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_122`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_123`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_124`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_125`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_126`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_127`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_128`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_129`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_130`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_131`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_132`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_133`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_134`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_135`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_136`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_137`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_138`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_139`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_140`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_141`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_142`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_143`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_144`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_145`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_146`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_147`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_148`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_149`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_150`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_151`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_152`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_153`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_154`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_155`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_156`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_157`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_158`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_159`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_160`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_161`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_162`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_163`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_164`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_165`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_166`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_167`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_168`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_169`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_170`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_171`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_172`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_173`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_174`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_175`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_176`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_177`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_178`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_179`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_180`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_181`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_182`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_183`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_184`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_185`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_186`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_187`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_188`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_189`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_190`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_191`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_192`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_193`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_194`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_195`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_196`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_197`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_198`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_199`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_200`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_201`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_202`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_203`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_204`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_205`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_206`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_207`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_208`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_209`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_210`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_211`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_212`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_213`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_214`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_215`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_216`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_217`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_218`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_219`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_220`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_221`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_222`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_223`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_224`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_225`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_226`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_227`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_228`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_229`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_230`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_231`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_232`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_233`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_234`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_235`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_236`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_237`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_238`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_239`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_240`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_241`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_242`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_243`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_244`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_245`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_246`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_247`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_248`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_249`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_250`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_251`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_252`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_253`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_254`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_255`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_256`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_257`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_258`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_259`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_260`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_261`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_262`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_263`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_moveq_rts`: Short code fragment that copies a location in the code to the stack, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_bra`: Short code fragment that copies a1 to a0, then jumps to another point in the code.
- `process_data_block_298f5a`: A 17-instruction routine executed from outside static flow at memory range a fixed address-a fixed address; its decompilation was skipped so no further behavioral detail is available.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_exec_task_port`: Saves a5 into a global variable, computes a self-relative base in a3, saves all data and address registers, then loads the ExecBase from supervisor memory.
- `frag_moveq_nop_move_rte`: Short code fragment that loads 0 into d0, then pauses for one no-operation step, then copies d0 to the memory at an offset from a3, then returns from the exception.
- `switch_chipset_and_restore`: Saves the stack pointer into a task structure field at offset 562, switches to a fixed alternate stack, loads the custom chip base into a6, and tests bit 0 of CIAA_PRA to branch.
- `frag_tst_bne_addq_move_nop_rte`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then copies 32 to a fixed memory address, then pauses for one no-operation step, then returns from the exception.
- `frag_movem_jsr_lea_move_nop_rte`: Short code fragment that saves registers on the stack, then calls another routine, then loads the address of a fixed memory address into a6, then copies 8192 to the memory at an offset from a6, then restores saved registers from the stack, then pauses for one no-operation step, then returns from the exception.
- `frag_move_jmp`: Short code fragment that copies 40960 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_jsr_ori`: Short code fragment that calls another routine, then merges 0 into d0 (5 times in a row).
- `frag_movea_moveq_lea_jsr_move_beq`: Short code fragment that copies the memory at a5 to a6, then loads 36 into d0, then loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to the memory at an offset from a5, then branches if the last result was zero, then loads 39 into d0, then loads the address of a fixed memory address into a1, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_system`: Parses a data structure with 32 entries of word, byte, word, and word fields into global tables, builds pointer arrays for sprite and animation data, fills a color ramp table, then configures the Amiga chipset by setting copper wait values, audio volumes to maximum, blitter interrupt handler, and enabling DMA and interrupts.
- `frag_move_clr_rts`: Short code fragment that copies 15 to the memory at an offset from a6, then clears the memory at an offset from a6 (4 times in a row), then returns.
- `initialize_audio_channels`: A large initialization routine that writes to audio channel length counters (AUD0LCH through AUD3LCH) and the CIA-A control register, performing setup of sound hardware parameters across 218 instructions.
- `handle_blitter_interrupt`: Tests a global byte at a fixed address, then writes value 25 to the CIA interrupt control register at a fixed address.
- `restore_audio_dma_registers`: Tests a global byte at a fixed address, saves a5-a6, loads the custom chip base into a5 and a data table pointer into a6.
- `process_data_block_29d1d0`: A 72-instruction routine executed from outside static flow at memory range a fixed address-a fixed address; its decompilation was skipped so no further behavioral detail is available.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_moveq_move_add_lea_jmp`: Short code fragment that calls another routine, then loads 0 into d0, then copies the memory at an offset from a4 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `frag_moveq_move_lsr_bclr_lea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then shifts d0 right by 3, then clears bit 0 of d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `update_timer_and_frame_counter`: Masks the low nibble of a byte at offset 5 of the structure in a4 and tests it; if nonzero, increments a counter at offset 47 and compares it against the masked value.
- `frag_moveq_and_move_add_cmp_bls_rts`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then adds d0 to d1, then loads 64 into d0, then compares d1 with d0, then branches if the comparison was lower or same (unsigned), then copies d1 to the memory at an offset from a4, then returns.
- `frag_move_cmpi_bls_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then compares d0 with 64, then branches if the comparison was lower or same (unsigned), then copies d0 to the memory at an offset from a4, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `initialize_four_audio_channels`: Repeatedly processes four audio channels by loading a descriptor pointer into a4, storing a word from offset 12 of the descriptor into offset 54, calling another routine via bsr, then using byte at offset 4 doubled as an index into a jump table to call one of several sub-handlers.
- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_lsr_bclr_lea_jmp_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then shifts d0 right by 3, then clears bit 0 of d0, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then jumps to another point in the code.
- `test_word_and_nop_fill`: Loads a 16-bit value from offset 32 of the structure in a4 into d0, branches past the body if it is zero, then executes a sequence of no-op ori instructions before returning.
- `test_byte_and_nop_fill`: Loads a byte from offset 5 of the structure in a4 into d1, branches past the body if it is zero, then executes a sequence of no-op ori instructions before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (lea.l, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_ori_jsr`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a5, then merges 0 into d0 (3 times in a row), then does the same 3 steps again, then merges 0 into d0, then copies a fixed memory address to the memory at a5, then calls another routine.
