# Game 4355 (MegaMotion v0.1): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04355). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2032262 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 161 of 161 named (0 author symbols), 161 of 161 described (97 by rule, 51 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 490 of 490 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1903 of 1903 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 149982 |
| code | 6198 |
| data | 1826924 |
| padding | 6 |
| unused | 49152 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 350 | 46 |
| Disk.1:bootblock | 1 | 63 | 2 |
| logged disk load from Disk.1 | 1 | 491 | 26 |
| logged disk load from Disk.1 | 1 | 469 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 201 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 278 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 51 | 28 |

## Cases handled

- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: custom-format (non-DOS) disk, 1611 non-empty blocks: matched against track-loaded segments
- MegaMotion_v0.1/MegaMotion_v0.1.hdf: hard-disk image (AmigaDOS OFS, 2176 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree MegaMotion_v0.1_hdf, which is recovered file by file; no block outside the filesystem holds data
- 2 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 186 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: 2 logged loads cover 142848 bytes of the image
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 2-11 (bytes 1024-6144) outside the filesystem hold data, not code (opcode density 0.010, entropy 4.57)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 13-49 (bytes 6656-25600) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.07)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 179-279 (bytes 91648-143360) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.14)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 290-389 (bytes 148480-199680) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.14)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 643-647 (bytes 329216-331776) outside the filesystem hold data, not code (opcode density 0.023, entropy 2.42)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 649-686 (bytes 332288-351744) outside the filesystem hold data, not code (opcode density 0.044, entropy 2.46)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 693-704 (bytes 354816-360960) outside the filesystem hold data, not code (opcode density 0.018, entropy 3.89)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 706-749 (bytes 361472-384000) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.50)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 991-1298 (bytes 507392-665088) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.56)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 1300-1310 (bytes 665600-671232) outside the filesystem hold data, not code (opcode density 0.023, entropy 7.08)
- MegaMotion_v0.1/MegaMotion_v0.1_hdf/MegaMotion/Data/Disk.1: blocks 1720-1759 (bytes 880640-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.35)
- 5 packed track region(s), 346624 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `update_port_b` (Disk.1 +an address loaded at an address (19456 bytes)): Modifies a hardware port register by setting specific bits, performing bitwise operations on a global register value, and then restoring the original register state. Kind: disk hardware check. Pass path: CIAB_PRB is read and modified with bitwise operations, suggesting a check against expected hardware state or a sync/signal verification.
- `initialize_hardware` (Disk.1 +an address loaded at an address (19456 bytes)): Configures several hardware registers including a port, interrupt control, and sound settings, while loading values from program memory locations to initialize system components. Kind: disk hardware check. Pass path: The routine initializes hardware registers (ADKCON, CIAB_PRB) and sets up interrupt masks. A successful check would proceed with normal operation after these hardware initializations, typically allowing the loader to continue reading tracks.
- `frag_asl_move_ori_or_eor_movem_rte` (runtime segment an address): Short code fragment that shifts d0 left by 3, then copies d0 to d1, then merges 129 into d0, then merges a fixed memory address into d0, then copies d0 to a fixed memory address, then exclusive-ors d1 into d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns from the exception. Kind: disk hardware check. Pass path: CIAB_PRB is modified according to input D0.b and then checked for specific bit patterns, with successful pass returning the original stack value.
- `configure_interrupts_and_audio` (runtime segment an address): Sets interrupt enable bits and configures audio control registers by copying values from a jump vector table and applying bitmask operations to hardware registers. Kind: disk hardware check. Pass path: The routine sets up ADKCON and INTENA registers, likely checking for specific disk drive hardware or track synchronization. The check passes if the disk is valid and the hardware responds correctly, allowing execution to continue normally..

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `configure_hardware_interrupts`: Allocates memory and configures hardware interrupt settings including CIA register modifications and custom chip interrupt control.
- `frag_suba_jmp`: Short code fragment that subtracts a4 from a4, then jumps to the address in a5.
- `frag_movea_jmp`: Short code fragment that copies an address to a3, then jumps to the address in a5.
- `frag_move_andi_rts`: Short code fragment that copies a location in the code to d0, then masks d0 with 65423, then returns.
- `frag_tst_btst_rts`: Short code fragment that tests a fixed memory address, then tests bit 5 of the memory at an offset from a7, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the top of the stack to a fixed memory address, then adds 2 to a7, then returns.
- `push_return_address_and_set_a3`: Makes room on the stack, moves the saved return address and a3 into the new slots, loads a3 with the address of the code at 3196, sets d0 to zero and d1 to a2, then returns.
- `set_bit1_in_a1_offset_e`: Pops the return address into d1, pushes the address of the code at 3196, pushes d1 back, sets bit 1 of the byte at offset 14 from a1, and returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_movem_bsr_lea_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loads the address of the memory at an offset from a5 into a1, then loads 0 into d0, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a6, then copies d0 to the memory at a6, then loads the address of a fixed memory address into a6, then returns.
- `frag_move_jmp`: Short code fragment that copies a location in the code to a fixed memory address, then jumps to the address in a0.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_moveq_move_cmpi_beq_rts`: Short code fragment that loads 4 into d0, then copies a location in the code to d1, then compares d1 with an address, then branches if the last result was zero, then compares d1 with an address, then branches if the last result was zero, then loads 1 into d0, then returns.
- `init_two_minus2_words_and_pointer_fields`: Writes minus two as a longword at a3, advances a3, stores the new a3 into fields of a4 and a2, writes minus two again, clears a word at a4 offset 386, skips the return address and returns.
- `copy_pointer_values`: If each of two pointers in a structure is non-null, copies a 32-bit value from the pointed-to entry into a fixed offset of another structure.
- `frag_subq_scc_ext_rts`: Short code fragment that subtracts 1 from d0, then sets d0 if the carry flag is clear, then sign-extends d0 (2 times in a row), then returns.
- `frag_moveq_not_ror_cmp_beq_lea_move_rts`: Short code fragment that loads 0 into d4, then inverts d0, then rotates d0 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies a fixed memory address to the memory at a1, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `disable_interrupts_and_return`: Disables interrupts by clearing bit 15 of the interrupt enable register when the condition flag is set, then returns with a value from the stack.
- `wait_for_vsync_and_disable`: Repeatedly checks if a global variable equals the vertical position register value, and disables a bit in a hardware register after three iterations.
- `calculate_scaled_offset`: Computes a value from three elements of a global array: it divides the third by 50, combines the first two using multiplications by 1440 and 60, and stores the result at a fixed offset in a structure.
- `update_game_state`: Updates game state by reading from memory locations, checking bit conditions, and writing specific values to memory based on those checks.
- `check_game_state`: Compares a byte value with constant 2 and branches to offset 3f0 if not equal, otherwise clears a register and loads a byte from a table into another register.
- `frag_move_btst_bne_bra`: Short code fragment that copies a location in the code to d0, then tests bit d1 of d0, then branches if the last result was not zero, then copies 28 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_disk_text`: Copies a character from a table to a global buffer, then calls a routine that updates the game state based on memory conditions.
- `frag_neg_move_ori_btst_bchg_seq_rts`: Short code fragment that negates the memory at an offset from a1, then copies d0 to d7, then merges 2 into d0, then tests bit d1 of d4, then merges 0 into d0, then flips bit 7 of the memory at an offset from a3, then sets d0 if the last result was zero, then returns.
- `frag_moveq_move_btst_seq_addi_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a3 to d1, then copies a location in the code to d0, then tests bit d1 of d0, then sets d0 if the last result was zero, then copies d0 to the memory at an offset from a1, then adds 44 to the top of the stack, then returns.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `frag_move_addi_rts_2`: Short code fragment that copies a location in the code to the stack, then adds an address to the top of the stack, then returns.
- `toggle_bit_and_increment`: Clears a bit in a table based on a value from memory, and if that bit was set, it sets another bit in a structure, increments a counter, and calls another routine twice.
- `frag_move_bra`: Short code fragment that copies 65537 to d1, then jumps to another point in the code.
- `frag_tst_bmi_move_rts`: Short code fragment that tests d2, then branches if the last result was negative, then copies an indexed entry from a0 to d3, then copies d3 to d1, then returns.
- `frag_move_bra_2`: Short code fragment that copies 280 to d1, then jumps to another point in the code.
- `frag_clr_moveq_lea_move_rts`: Short code fragment that clears the memory at an offset from a1, then loads 12 into d4, then loads the address of a location in the code into a6, then copies a4 to the memory at a6, then loads the address of a location in the code into a6, then returns.
- `frag_cmpa_beq_jmp`: Short code fragment that compares a4 with a location in the code, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_bsr_jmp`: Short code fragment that loads the address of the memory at an offset from a5 into a6, then calls another routine, then jumps to the address in a6.
- `frag_move_addi_rts_3`: Short code fragment that copies a location in the code to the stack, then adds 32 to the top of the stack, then returns.
- `allocate_and_configure`: Allocates memory using a system call and configures hardware interrupt settings including CIA register modifications and custom chip interrupt control.
- `frag_move_cmpi_bne_moveq_rts`: Short code fragment that copies 135 to d1, then compares d0 with 1620, then branches if the last result was not zero, then loads 66 into d1, then returns.
- `multiply_and_call`: Multiplies two values by 512, performs a calculation with them, and calls a routine through a function pointer table.
- `setup_hardware_ports`: Configures multiple hardware registers including CIA interrupt control and custom chip registers, sets up a memory address for interrupt handling, and then returns.
- `check_joystick_and_loop`: Checks joystick input and vertical position registers, performs bit manipulation on a hardware register, and enters an infinite loop while checking for specific conditions.
- `frag_pea_move_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.

### Disk.1:bootblock

- `initialize_coprocessor`: Initializes a coprocessor by setting up a data structure with multiple values, writing it to a hardware register, and calling another routine repeatedly with different values.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then returns.

### logged disk load from Disk.1

- `open_graphics_library`: Opens the graphics library, performs a loop that initializes DMA tables and updates a hardware register, then repeatedly calls another routine and executes trap instructions with specific parameters.
- `loop_with_trap_calls`: Executes a loop that makes system calls through trap instructions, updates a table value, and continues looping until a negative value is encountered.
- `process_hunk_data`: Processes Amiga DOS hunk type codes and manages memory allocation for executable loading, handling relocation and data copying operations based on the hunk type.
- `initialize_dma_tables`: Loads several address pointers from program data into global variables at specific offsets, effectively setting up DMA transfer tables for hardware operations.
- `frag_move_lea_bsr_rte`: Short code fragment that copies 20131 to a fixed memory address (5 times in a row), then loads the address of a location in the code into a5, then calls another routine (2 times in a row), then returns from the exception.
- `frag_bsr_move_rte`: Short code fragment that calls another routine, then copies a location in the code to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_bsr_rte`: Short code fragment that calls another routine, then returns from the exception.
- `frag_lea_move_rte`: Short code fragment that loads the address of a location in the code into a0, then copies 1 to the memory at a0, then returns from the exception.
- `initialize_memory`: Allocates memory using a global variable as size parameter and stores the result at an offset in a global structure, then calls two other routines and returns the original D1 register value.
- `allocate_and_process_memory`: Saves all general-purpose and address registers to stack, allocates memory using a system call, processes hunk data for executable loading, and then restores saved registers before returning.
- `free_memory_blocks`: Iterates through a linked list of memory blocks, freeing each block using a system routine while updating the pointer to the next block in the chain.
- `update_port_b`: Modifies a hardware port register by setting specific bits, performing bitwise operations on a global register value, and then restoring the original register state.
- `frag_movem_addi_move_lsr_bsr_rts`: Short code fragment that saves registers on the stack, then adds 4 to d0, then copies d0 to d1, then shifts d1 right by 2, then calls another routine, then restores saved registers from the stack, then returns, then restores saved registers from the stack (2 times in a row), then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a5 (2 times in a row), then copies the memory at an offset from a6 to the memory at an offset from a5 (2 times in a row), then copies 16347 to the memory at an offset from a6, then returns.
- `initialize_hardware`: Configures several hardware registers including a port, interrupt control, and sound settings, while loading values from program memory locations to initialize system components.
- `initialize_and_process_2`: Initializes data structures and processes input values through bitwise operations, storing results in a lookup table.
- `initialize_and_process`: Initializes data structures and processes input values through bitwise operations, storing results in a lookup table.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_btst_bne_beq_jmp`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a6 to d0, then tests bit 1 of d0, then branches if the last result was not zero, then tests bit 2 of d0, then branches if the last result was zero, then copies the top of the stack to d0, then jumps to another point in the code.
- `frag_move_rte`: Short code fragment that copies 1 to the memory at an offset from a3, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_bra_3`: Short code fragment that copies 2 to d0, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies 1000 to d0, then loops back while counting down d0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_movem_move_subi_bne_dbra_rts`: Short code fragment that saves registers on the stack, then copies 1000 to d2, then subtracts 1 from d2, then branches if the last result was not zero, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `initialize_timer`: Writes a timer control value to a CIA register, sets timer low and high bytes, then waits for a timer interrupt flag to clear before proceeding.

### logged disk load from Disk.1

- `frag_bset_ori`: Short code fragment that sets bit d1 of an indexed entry from a3, then merges 0 into d0, then merges 0 into d2, then merges 0 into d0, then merges 0 into d1, then merges 73787 into the memory at a6 (advancing a6), then merges 233 into d0.
- `process_hunk_headers_3`: Reads and modifies Amiga hunk-type data structures, updating relocation information and handling executable loading codes while processing a hunk header list.
- `process_hunk_headers`: Reads and modifies Amiga hunk-type data structures, updating relocation information and handling executable loading codes while processing a sequence of memory blocks.
- `process_hunk_data_2`: Processes Amiga hunk-type data structures, handling relocation and loading operations based on specific type codes.
- `process_data_blocks_2`: Iterates through a data structure, performing arithmetic operations on word values and copying memory blocks based on specific conditions.
- `frag_movea_subq_bcs_adda_bra`: Short code fragment that copies a5 to a1, then subtracts 4 from a1, then subtracts 1 from d1, then branches if the carry flag is set, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then jumps to another point in the code.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 4 to a1, then returns.
- `process_data_blocks`: Processes data blocks by iterating through a structure, performing arithmetic operations on word values, and copying memory blocks based on conditional branches.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_dma_tables_2`: Initializes DMA transfer tables by loading address pointers from program data into global variables at specific offsets.
- `frag_lsr_beq_rts`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_beq_roxl_dbra_rts`: Short code fragment that loads 0 into d1, then shifts d5 right by d4, then branches if the last result was zero, then rotates d1 left through the extend flag by d4, then loops back while counting down d0, then returns.
- `frag_move_roxr_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then jumps to another point in the code.
- `process_data_block`: Processes data using multiple subroutines with conditional branches, performs arithmetic operations on word values, and copies memory blocks based on comparison results.
- `frag_bsr_move_add_dbra_cmpa_bcs_rts`: Short code fragment that calls another routine, then copies d1 to d3, then adds d4 to d2, then copies an indexed entry from a3 to the memory just below a3 (moving a3 down), then loops back while counting down d2, then copies a3 to a fixed memory address, then compares a2 with a3, then branches if the carry flag is set, then returns.
- `frag_bset_ori_2`: Short code fragment that sets bit d1 of an indexed entry from a3, then merges 0 into d0, then merges 0 into d2, then merges 0 into d0, then merges 0 into d1, then merges 12832 into the memory at a6 (advancing a6), then merges 233 into d0.
- `process_hunk_headers_4`: Reads and processes AmigaDOS hunk type codes from a data stream, updating pointers and counters based on the hunk structure.
- `process_hunk_headers_2`: Reads and processes AmigaDOS hunk type codes from a data stream, updating pointers and counters based on the hunk structure.
- `process_hunk_data_3`: Processes AmigaDOS hunk type codes by reading and interpreting data, updating pointers and counters, and performing memory operations based on the hunk types.
- `process_graphics_data`: Processes graphics data by reading and interpreting hunk type codes, updating pointers and counters, and performing memory operations based on the code values.
- `frag_movea_subq_bcs_adda_bra_2`: Short code fragment that copies a5 to a1, then subtracts 4 from a1, then subtracts 1 from d1, then branches if the carry flag is set, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then jumps to another point in the code.
- `tiny_addq_rts_2`: Small routine of 2 instructions that adds 4 to a1, then returns.
- `handle_graphics_data`: Handles graphics data processing by comparing values with AmigaDOS hunk type codes and performing memory operations based on the comparison results.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_moveq_movea_move`: Short code fragment that loads the address of a location in the code into a5, then loads 3 into d6, then loads 1 into d4, then loads 7 into d7, then loads 1 into d5, then copies a3 to a2, then copies the memory just below a0 (moving a0 down) to d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `validate_and_modify`: Validates a word value against a register, clears a bit in memory, modifies byte values through OR operations, and calculates an address using a register offset.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `execute_interrupt_handler`: Executes a trap routine, calls a function pointer, updates a custom register, checks a return value for negative condition, and continues execution in a loop.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_cmpi_beq_bra`: Short code fragment that loads the address of a location in the code into a5, then copies the memory at a4 (advancing a4) to d0, then compares d0 with 1011, then branches if the last result was zero, then compares d0 with 1001, then branches if the last result was zero, then compares d0 with 1002, then branches if the last result was zero, then jumps to another point in the code.
- `allocate_memory_blocks`: Allocates memory blocks using a system call and stores the results in specific memory locations based on a counter value.
- `update_memory_pointer`: Updates a memory pointer by calculating a value, storing it in a specific location, and then branching to another routine with a loop counter.
- `handle_hunk_relocation`: Processes AmigaDOS hunk relocation data, allocates memory blocks, handles different hunk types, and manages linked list structures for memory management.
- `frag_movea_adda_move_subq_dbra_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then adds 8 to a0, then copies the memory at a4 (advancing a4) to d2, then subtracts 1 from d2, then copies the memory at a4 (advancing a4) to the memory at a0 (advancing a0), then loops back while counting down d2, then jumps to another point in the code.
- `frag_subi_bpl_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a5, then branches if the last result was not negative, then copies the memory at an offset from a5 to d0, then returns.
- `setup_jump_vectors`: Sets up multiple jump vector entries by loading addresses from program code and storing them to specific memory locations in a data structure.
- `frag_bsr_move_rte_2`: Short code fragment that calls another routine, then copies a location in the code to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_lea_move_rte_2`: Short code fragment that loads the address of a location in the code into a0, then copies 1 to the memory at a0, then returns from the exception.
- `allocate_memory_block`: Allocates a memory block using the exec library, stores the result in a global variable, and calls other routines for further processing if allocation succeeds.
- `frag_jsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `free_memory_blocks_2`: Frees allocated memory blocks by calculating addresses, retrieving memory pointers, and calling a memory deallocation function in a loop until a zero value is encountered.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_asl_move_ori_or_eor_movem_rte`: Short code fragment that shifts d0 left by 3, then copies d0 to d1, then merges 129 into d0, then merges a fixed memory address into d0, then copies d0 to a fixed memory address, then exclusive-ors d1 into d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_movem_addi_move_lsr_bsr_rts_2`: Short code fragment that saves registers on the stack, then adds 4 to d0, then copies d0 to d1, then shifts d1 right by 2, then calls another routine, then restores saved registers from the stack, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `configure_interrupts`: Configures interrupt settings by loading addresses, storing register values, setting interrupt enable bits, and updating custom hardware registers with specific values.
- `configure_interrupts_and_audio`: Sets interrupt enable bits and configures audio control registers by copying values from a jump vector table and applying bitmask operations to hardware registers.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `shift_and_store_bits_2`: Performs bit shifting operations on data values and stores the results into a buffer, with conditional logic based on shift results.
- `decrement_and_check`: Decrements a word value in a register until it reaches zero, then returns immediately without performing any additional operations.
- `shift_and_store_bits`: Performs bit shifting operations on data values and stores the results into a buffer, with conditional logic based on shift results.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `rotate_and_shift_bits`: Performs bit rotation and shifting operations on data values using multiple registers, with conditional branches based on the results of these operations.
- `empty_stub_9`: Contains no executable instructions and returns immediately without performing any operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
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
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
