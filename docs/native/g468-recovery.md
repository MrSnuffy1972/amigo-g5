# Game 468 (Brutal - Paws of Fury): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00468). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1823952 top-level bytes in 35 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 50 raw-word lines |
| Functions named and described | pass, 290 of 290 named (0 author symbols), 290 of 290 described (91 by rule, 165 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1262 of 1262 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5239 of 5239 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 49240 |
| code | 18552 |
| data | 1750516 |
| padding | 12 |
| unused | 5632 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf:bootblock | 1 | 47 | 2 |
| Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf:bootblock | 1 | 26 | 1 |
| logged disk load from Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf boot-block load | 1 | 366 | 54 |
| logged disk load from Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf boot-block load | 1 | 188 | 19 |
| logged disk load from Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf boot-block load | 1 | 260 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3866 | 185 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 458 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 1 |

## Cases handled

- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 1 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 2 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 1 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf: the boot block reads 30720 bytes from disk offset 594944 to an address (found statically); recovered as a unit
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 1 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf: the boot block reads 30720 bytes from disk offset 625152 to an address (found statically); recovered as a unit
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 2 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf: the boot block reads 2560 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- 6 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-k3r1s0): 1008 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 111 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 1 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf: 2 logged loads cover 60928 bytes of the image
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 1 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf: blocks 1281-1759 (bytes 655872-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.18)
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 2 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf: 1 logged loads cover 2560 bytes of the image
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 2 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf: blocks 11-11 (bytes 5632-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.34)
- brutal - paws of fury (1995)(gametek)(m3)[cr hlm][t +4 hlm](disk 2 of 2)/Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf: blocks 17-1759 (bytes 8704-901120) hold 30 packed streams (C: Compact, F: Freeze/Melt 1.x, RNC1: Rob Northen RNC1 Compressor) found by scanning, 93% of the bytes
- 1 packed track region(s), 592896 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf:bootblock

- `execute_boot_sequence`: Calls another routine, retrieves a function pointer from a global variable, and if not null, enters a loop that sets values in a structure, calls a routine from a global table, and continues until a byte in the structure is zero, then calls two more routines from global pointers and finally calls the retrieved function pointer.
- `perform_io_operations`: Sets specific values in a structure pointed to by a6, calls a routine from a global table, calls another routine, updates the structure with different values, calls the global table routine again, and calls a final routine before returning.

### Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf:bootblock

- `initialize_boot_system_alt`: Allocates memory via a global table routine, then enters a loop that populates a structure with a jump table address and specific constants before calling a routine from the global table, continuing until a byte at an offset in the structure is zero, then calls two more routines from global tables and executes the jump table routine.

### logged disk load from Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf boot-block load

- `copy_memory_forward`: Copies a 32-bit word from the source at a0 to the destination at a1 in a loop, decrementing a counter in d0, and branches to a final instruction if the counter is not zero.
- `copy_memory_block_decrementing`: Copies a block of memory from a source to a destination by decrementing pointers and a counter in a loop, then returns.
- `decrement_and_jump`: Decrements a word in d6, stores the result in d3, loads a pointer into a6, sets d4 to eight, and jumps to the address in a4.
- `push_and_loop`: Stores a byte from register d6 to the location pointed to by a2, decrements a counter in d3, and branches if the counter is not zero.
- `test_and_branch_zero`: Tests a byte in d6 and branches to another routine if it is zero, otherwise it branches to a different location.
- `jump_via_table`: Loads a pointer into a6 from a relative offset and jumps to the address in a4.
- `increment_and_branch`: Adds 6 to d6 and branches to another routine.
- `jump_to_indirect_address`: Sets d4 to 10, loads a pointer into a6 from a relative offset, and jumps to the address in a4.
- `branch_with_constant`: Sets d4 to 16 and performs a short branch.
- `initialize_data_transfer_parameters`: Loads several pointers and constants from a relative table into registers, sets a register to three, and jumps to a destination address.
- `compare_and_indirect_jump`: Compares a byte in d6 to six, branches if it is less than six, branches if it is equal to six, otherwise loads a pointer into a6 and jumps to the address in a5.
- `load_jump_table_pointer`: Loads a pointer into a6 from a relative offset and jumps to the address in a5.
- `compare_byte_and_jump`: Compares a byte in d6 to 2, branches if the value is less than 2, branches if the value is equal to 2, otherwise loads a pointer into a6 from a relative offset, sets d4 to 1, and jumps to the address in a4.
- `jump_to_address`: Sets register d4 to 2 and jumps to the address contained in a4.
- `load_constant_and_branch`: Loads the constant 3 into register d3 and branches to a relative offset.
- `test_byte_and_branch`: Sets d3 to 1, tests the byte in d6, and branches to one of two different locations based on the result.
- `test_byte_and_load_pointer`: Tests the byte in d6 and branches to one of two different locations; otherwise, it loads a pointer into a6 from a relative offset and performs a branch.
- `branch_on_byte_value`: Tests a byte in register d6 and branches to one of two different locations based on the result.
- `branch_on_byte_comparison`: Compares a byte in register d6 to 3 and branches if it is less than 3; otherwise, it loads a pointer from a relative offset into register a6 and jumps to the address in register a5.
- `compare_and_jump_indirect`: Compares a byte in d6 to 3, branches if it is less than 3, otherwise loads a pointer into a6 from a relative offset and jumps to the address in a5.
- `compare_byte_and_load_pointer`: Compares a byte in d6 to 3, branches if the value is less than 3, otherwise sets d4 to 8, sets d3 to 10, loads a pointer into a6 from a relative offset, and jumps to the address in a4.
- `add_and_branch`: Adds the contents of register d6 to d3, loads a pointer into a6 from a relative offset, and performs a branch.
- `test_and_branch_on_zero`: Tests a byte in a register and branches to another routine if it is zero; otherwise, it loads a pointer into a register from a relative offset and branches to another routine.
- `set_registers_and_branch_2`: Sets d4 to 8 and d2 to 2, then performs a short branch.
- `set_registers_and_branch`: Sets d4 to 9, d2 to 258, and performs a short branch to another location.
- `branch_on_zero`: Checks if d6 is zero, otherwise it sets d4 to 10, d2 to 770, loads a pointer into a6 from a relative offset, and jumps to the address in a4.
- `copy_and_decrement_loop`: Adds d2 to d6, sets a6 to the value in a2 plus the value in d6, copies a byte from the memory pointed to by the new a6 to the memory pointed to by a2, and loops using d3 as a counter before branching to another location.
- `load_constant_and_branch_2`: Loads the constant 7 into register d3 and branches to a relative offset.
- `load_constant_and_branch_3`: Loads the constant 4 into register d3 and branches to a relative offset.
- `compare_byte_and_branch`: Sets d3 to 2, compares the byte in d6 to 1, and branches to one of three different locations based on the comparison result.
- `clear_register_and_branch_relative`: Clears register d6 and performs a relative branch to another routine.
- `loop_rotate_and_jump`: Performs a logical shift left on d5, branches if the result is zero, otherwise performs a rotate left through carry on d6, and executes a loop using a decrement and branch instruction before jumping to the address in a6.
- `loop_copy_and_rotate`: Compares two pointers, and if they are not equal, moves a longword from the pointer in a0 to d5, writes a word from d3 to an offset of 384 in a3, rotates d5 with the carry flag, and loops back to an earlier instruction.
- `copy_and_process_data`: Copies a block of bytes from one memory location to another in a loop, then processes a second block of data by comparing bytes against global variables and storing results into a structure before calling a routine via a pointer.
- `transfer_and_jump`: Stores a byte from d0 at the memory location pointed to by a2 minus 1, loads a new address into a2 from a PC-relative offset, writes two words to offsets 150 and 154 of the structure in a4, and jumps to the address in a2.
- `copy_bytes_to_table`: Copies two bytes from the memory pointed to by a0 to the memory pointed to by a2, decrements d2, and loops if d2 is not zero; then it stores the second byte into a table at offset 448 of the structure in a4 and branches to another location.
- `copy_and_store_data`: Performs a loop that copies bytes from a memory location to a destination pointed to by a2 while decrementing a counter, then stores a 16-bit value at an offset of 416 from a pointer in a4 and performs an indirect jump.
- `copy_block_direction_aware`: Computes the byte count as the difference between a destination pointer loaded from a global table at offset 98 and the source pointer in a0, then copies that many bytes longword by longword either forward (post-increment) or backward (pre-decrement) depending on whether the source is below or above the destination.
- `frag_subq_move_lea_moveq_jmp`: Short code fragment that subtracts 1 from d6, then copies d6 to d3, then loads the address of a location in the code into a6, then loads 8 into d4, then jumps to the address in a4.
- `frag_move_dbra_lea_bra`: Short code fragment that copies d6 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra_moveq_lea_jmp`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code, then loads 3 into d4, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `dispatches_via_jump_table`: Adds 6 to d6 and branches to a shared dispatch point, or alternatively loads constants into d4 (10 or 16) and jumps through a4.
- `frag_cmp_bcs_beq_lea_jmp`: Short code fragment that compares d6 with 6, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to the address in a5, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_beq_lea_moveq_jmp`: Short code fragment that compares d6 with 2, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then loads 1 into d4, then jumps to the address in a4.
- `frag_moveq_jmp_bra_tst_beq`: Short code fragment that loads 2 into d4, then jumps to the address in a4, then loads 3 into d3, then jumps to another point in the code, then loads 1 into d3, then tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_lea_bra`: Short code fragment that tests d6, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bcs_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_lea_jmp_2`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_moveq_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads 8 into d4, then loads 10 into d3, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_add_lea_bra`: Short code fragment that adds d6 to d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra_move_lea_jmp`: Short code fragment that tests d6, then branches if the last result was not zero, then loads 7 into d4, then loads 2 into d2, then jumps to another point in the code, then loads 8 into d4, then copies 130 to d2, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `copy_bytes_backward_loop`: Copies d3 bytes backward from source address (a2 + d2 + d6) to destination at a2, decrementing both pointers each iteration, then branches through a jump table.
- `packs_words_and_copies_bytes`: Decrements a counter in d4 each iteration, shifting d5 left until it becomes zero, then walks backward through a word array bounded by pointers in a0 and a1, storing each word at offset 384 of the structure in a3 and packing bits into d5.

### logged disk load from Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 1 of 2).adf boot-block load

- `copy_memory_block_decrementing_2`: Calculates the number of 4-byte words to copy by subtracting a destination pointer from a value loaded from a table, then copies words from a source pointer in a0 to a destination pointer in a1 in a loop until the counter reaches zero.
- `copy_memory_block_2`: Copies a block of memory from one location to another using a count stored in a register.
- `decrement_and_jump_to_table`: Decrements a byte in a register, moves it to a counter, and performs an indirect jump to a location relative to the program counter.
- `store_byte_and_branch`: Stores a byte from register d6 at the address pointed to by register a2, decrements d3 and branches if it is not zero, loads a pointer into register a6, and branches to another routine.
- `branch_based_on_byte_comparison`: Compares a byte in register d6 to zero and branches to another routine if equal, otherwise branches to another routine; if not branched, it loads a constant into register d4 and jumps to a pointer stored in register a4 using an address calculated from the program counter.
- `increment_and_jump_indirect`: Adds 6 to a word in d6, branches to an earlier instruction, sets d4 to 10, loads a pointer into a6, and jumps to the address in a4.
- `copy_and_dispatch_data`: Copies a block of data from a source table to a destination buffer, then performs a comparison on a byte in register d6 to determine a branch target, before calling a routine via an indirect jump.
- `compare_byte_and_jump_indirect`: Compares a byte in d6 to 6 and branches if it is less than 6 or equal to 6, otherwise it loads a pointer into a6 and jumps to the address in a5.
- `compare_and_jump`: Compares d6 to the constant 2, branches if it is less than 2 or equal to 2, otherwise loads a pointer into a6 from a relative offset, sets d4 to 1, and jumps to the address in a4.
- `test_and_branch_logic`: Sets d4 to 2 and jumps to the address in a4, otherwise it sets d3 to 3 and branches, or sets d3 to 1 and branches if a byte in d6 is not zero.
- `test_and_load_pointer`: Tests a byte in d6, branches if it is zero, otherwise loads a pointer into a6 and branches to another location.
- `test_and_branch_d6`: Tests the byte in register d6 and branches to another routine if it is zero, otherwise it branches to another routine.
- `branch_on_byte_comparison_2`: Compares a byte in d6 to 3 and branches if it is less than 3; otherwise, it loads a pointer into a6 from a relative offset and performs an indirect jump using the address in a5.
- `branch_on_byte_value_and_jump`: Compares a byte in d6 to 3 and branches if it is less than 3; otherwise, it loads a pointer from a relative address into a6 and jumps to the address held in a5.
- `branch_on_byte_comparison_with_constants`: Compares a byte in d6 to 3 and branches if it is less than 3; otherwise, it sets d4 to 8, d3 to 10, loads a pointer into a6 from a relative offset, and performs an indirect jump using the address in a4.
- `add_and_branch_relative`: Adds the byte in d6 to d3, loads a pointer into a6 from a relative offset, and branches to another location.
- `select_parameter_and_jump`: Tests a byte in d6 and branches if it is non-zero; otherwise, it sets d4 to 7 and d2 to 2.
- `copy_memory_backwards`: Decrements two pointers and a counter in a loop to copy a block of memory backwards, then performs an indirect jump to an address from a table.
- `copy_and_process_string_data`: Copies a block of memory from one location to another using a loop, then performs a string-processing operation that compares bytes against specific values and writes results to a structure at an offset of 384.

### logged disk load from Brutal - Paws of Fury (1995)(GameTek)(M3)[cr HLM][t +4 HLM](Disk 2 of 2).adf boot-block load

- `load_address_and_trap`: Loads a relative address into a0, stores that address in a global variable at offset 128, and executes a trap.
- `copy_memory_block`: Copies a block of code from one memory location to another using a decrementing loop and initializes several global variables to a specific value.
- `fill_and_store_data`: Clears two separate blocks of memory using loops, calls another routine, and then writes several 16-bit and 32-bit values to various offsets of a structure pointed to by a6, including a write to a hardware color register, before entering an infinite loop.
- `copy_and_verify_data_block`: Checks a magic constant, then copies a block of memory using a loop that moves 8-byte chunks and performs alignment adjustments.
- `copy_memory_blocks_and_append_data`: Performs a series of memory block copies using nested loops and calls copy_memory_blocks, then appends a sequence of bytes from a table to a destination pointer based on a count in a register.
- `copy_memory_blocks`: Performs multiple loops to copy blocks of memory between various pointers and returns a value from a location at offset 416 from a pointer on the stack.
- `return_stack_values`: Saves a 32-bit value from d1 onto the stack and returns two values stored on the stack.
- `parse_bit_table`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `mask_and_conditional_call`: The routine masks a word from a register with a word from a register and, if a byte from a register is less than a byte from a register, it calls another routine and uses its returned word as the result; otherwise it returns the masked word.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `accumulate_memory_bytes`: Reads bytes from a memory location pointed to by a register and accumulates them into a 32-bit value.
- `generate_bitmask_table`: Iterates through a sequence of values to calculate and store bitwise masks and shifted bit patterns into a memory buffer using bitwise shifts and logical operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_trap`: Short code fragment that copies an address to a fixed memory address, then raises software trap 0.
- `frag_move_lea_clr_bsr_jmp`: Short code fragment that copies 9984 to the status register, then loads the address of a fixed memory address into a7, then copies 136 to a fixed memory address, then copies 1 to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then jumps to another point in the code.
- `initialize_display_mode_one`: Disables interrupts and DMA, sets up eight interrupt vectors, configures the display window start and stop positions, selects a 2-plane bitplane display mode, loads a coprocessor list address, enables specific interrupts and DMA channels, polls until bit 6 of DMACONR is set, then writes -1 to a global variable before returning.
- `initialize_display_mode_two`: Disables interrupts and DMA, sets up eight interrupt vectors with a different copper interrupt handler than the first variant, configures a wider display window start position, selects a 2-plane bitplane display mode, loads a coprocessor list address, enables specific interrupts and DMA channels, polls until bit 6 of DMACONR is set, then writes -1 to a global variable before returning.
- `initialize_display_with_modulo`: Disables interrupts and DMA, sets up eight interrupt vectors, configures the display window start and stop positions, selects a 2-plane bitplane display mode with both bitplane modulo registers set to 22 for line skipping, loads a coprocessor list address, enables specific interrupts and DMA channels, polls until bit 6 of DMACONR is set, then writes -1 to a global variable before returning.
- `handle_keyboard_interrupt`: CIAA interrupt handler that checks for a keyboard event via bit 3 of the interrupt control register, reads the serial data register, sets the CIA shift register direction to output (value 87), and either stores the decoded key code into a global variable or clears it.
- `handle_vblank_sprite_reload`: On vertical blank interrupt (bit 5 of CIA-A interrupt request), acknowledges the interrupt, increments a frame counter, and if a dirty flag is set copies eleven interleaved word pairs from a source buffer into a sprite structure at offsets 2 through 42 in steps of 8.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `handle_copper_interrupt`: Checks bit 5 of the interrupt request register and, if set, acknowledges it by writing to the same register.
- `handle_raster_interrupt_and_copy_palette`: Reads the interrupt request register and if bit 5 is set, acknowledges it by writing 32 to the interrupt request clear register, increments a global counter, then copies 16 longwords from a fixed table at address a fixed address into consecutive COLOR00 through COLOR15 registers in a loop stepping by 2 words.
- `run_frame_logic_and_update_entities`: Clears a byte at offset 37 of the structure in a5, copies 14040 longwords from a fixed source to a destination buffer in a loop, then computes two indexed pointers from a frame counter stored at offset 0 of the structure in a5 and calls another routine twice with different source data.
- `run_frame_update_and_entity_checks`: Raises the interrupt priority mask, calls six subroutines, initializes two global values, then lowers the mask and calls additional routines including a blit routine.
- `update_camera_scroll_and_blit`: Increments a frame counter at offset 4 of the camera structure, decrements an invulnerability timer, and on expiry swaps two 38-byte palettes via helper calls.
- `frag_lea_cmpi_beq_exg_rts`: Short code fragment that loads the address of a fixed memory address into a3, then loads the address of a fixed memory address into a4, then compares the memory at an offset from a5 with 2, then branches if the last result was zero, then exchanges a3 and a4, then returns.
- `build_sprite_strip_and_run_frame_loop`: Compares a byte at offset 105 of two caller-supplied structures and, if they match or a global flag is zero, selects one of three fixed source tables; otherwise returns.
- `update_sprite_positions_seven_times`: Loops up to 7 times over an array of 8-byte entries starting at a fixed address; for each entry it reads x and y coordinates plus a velocity index, looks up signed byte deltas from a table indexed by the velocity value, adds those deltas to the position, advances the velocity index by 2, and calls a blit routine when a frame counter field drops below 48.
- `compute_scroll_offset_values`: Calls a routine through a function-pointer table indexed by a global word, then reads a 16-bit value from offset 4 of the structure in a5, masks it to 4 bits and shifts left by 4 to produce an offset.
- `copy_mask_nibbles_compare_arrays`: Copies 48 words from one table to another, masks 16 words at an intermediate offset to their low nibble, then tail-calls a routine that compares each of the 48 destination words against each of the 16 mask nibbles, adjusting values by adding or subtracting powers of 256 when nibbles differ.
- `initialize_level_state_variables`: Calls a helper routine twice with different pointer and data pairs to set up two structures, then writes 1 to a byte at offset 98 of one structure.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 7 into d1, then clears the memory at a1 (advancing a1), then loops back while counting down d1, then loads the address of a fixed memory address into a0, then loads 15 into d1, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_movea_move_moveq_clr_addq_dbra_bra`: Short code fragment that copies a3 to a1, then copies d0 to the memory at a3, then loads 58 into d0, then clears the memory at an offset from a1, then adds 1 to a1, then loops back while counting down d0, then copies 127 to the memory at an offset from a3 (2 times in a row), then loads 0 into d4, then jumps to another point in the code.
- `queue_sprite_blit_frames`: Reads animation state fields from the structure at a5 (frame counter, direction, sprite index) to select chip-memory source and destination addresses for one or more sprite frames, then tail-calls a shared blit routine with those parameters.
- `parse_commands_advancing_offset`: Iterates over a byte-encoded command stream pointed to by a0, storing the current word offset from d0 into a global variable at offset 16 of the structure in a5.
- `frag_addq_move_bra`: Short code fragment that adds 8 to d1, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `setup_blit_sprite_frame`: Computes source and destination addresses for a sprite blit using lookup tables indexed by input parameters, then tail-calls a shared routine with width 513, height 50, and 16 as arguments.
- `parse_commands_copying_sprite_data`: Iterates over a byte-encoded command stream pointed to by a0, using a destination pointer in a1.
- `parse_byte_stream_with_stride_loop`: Stores d0 at offset 16 of the structure in a5, then reads bytes sequentially from the buffer in a0; if a byte is zero it exits the inner loop and advances d1 by 8 while restoring d0, if negative it returns, and if greater than 47 it calls another routine with d0 before advancing d0 by 8 and repeating.
- `frag_addq_move_bra_2`: Short code fragment that adds 8 to d1, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `queue_blit_descriptors_2`: Computes source and destination addresses for five blit operations using lookup tables at fixed memory locations, then writes copper-list move instructions into a structure pointed to by a6.
- `parse_byte_stream_with_column_offset`: Stores d0 into a global variable, then reads bytes from the buffer in a0; on zero it advances d1 by 8 and restores d0 from the global, on negative it returns, and on values greater than 47 it calls another routine with d0 and d1, then adds a word from a local table (indexed by d2 doubled) to d0 before looping.
- `queue_sprite_blit_descriptors`: Computes a chip-memory source address from tile coordinates in d0 and a row index in d1, selects a sprite graphic table based on d2, then fills six blit descriptor slots in the structure pointed to by a6 (at offsets 64 through 103).
- `parse_byte_stream_with_row_stride_sixteen`: Stores d0 into a global variable, then reads bytes from the buffer in a0; on zero it advances d1 by 16 and restores d0 from the global, on negative it returns, and on values greater than 47 it calls another routine with d0 and d1, then adds a word from a local table (indexed by d2 doubled) to d0 before looping.
- `frag_addi_bra`: Short code fragment that adds 10 to d0, then jumps to another point in the code.
- `frag_addi_move_bra`: Short code fragment that adds 16 to d1, then copies a location in the code to d0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `build_blit_descriptor_list`: Computes chip-memory source addresses from two index registers and builds five copper-list blit descriptor entries in the structure pointed to by a6, each entry specifying a source address, destination address, control word of 1026 (word-move mode), and dimension values.
- `frag_move_moveq_addq_dbra_rts`: Short code fragment that copies 40 to d0, then loads 0 into d1, then copies d1 to the memory at a5, then adds 1 to a5, then loops back while counting down d0, then returns.
- `frag_move_cmp_beq_dbra_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a location in the code, then branches if the last result was zero, then loops back while counting down d1, then returns.
- `initialize_display_and_clear_screen`: Raises the interrupt priority level, calls a setup routine twice (toggling a global flag between calls), then calls three subroutines for display initialization.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `load_disk_sector_with_validation`: Loads a disk sector by setting up parameters (track number from a global, sector value 1750, head 1) and calling a DMA transfer routine at elevated interrupt level.
- `reload_screen_if_index_changed`: Compares a global word holding the current screen index against a second global word; if they are equal it returns immediately with d1 set to zero.
- `frag_moveq_bra`: Short code fragment that loads 4 into d7, then jumps to another point in the code.
- `reload_second_screen_if_changed`: Calls a data-transfer routine, then masks a value in d7 with 3 and stores the result into a global.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `read_disk_word_pair_and_transfer`: Doubles an index in d0, reads two consecutive 16-bit words from a table pointed to by a1 at that offset into d1 and d2, then loads a global value and a fixed chip-memory address before calling a DMA transfer routine at elevated interrupt level.
- `copy_sprite_data_and_call_subroutines`: Sets a global variable to 2, calls another routine, then conditionally sets it to 3490 or 3489 and makes additional subroutine calls.
- `decompress_and_relocate_rnc_data`: Calls an RNC decompression helper on the buffer in a0, then adds the compressed size to each of 86 longword entries in-place.
- `poll_input_and_dispatch_by_state`: Clears d2, calls a joystick-reading routine, and if the result is nonzero branches away.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `combine_two_input_handler_results`: Clears d2, calls another routine to dispatch an input handler, checks if d2 is nonzero and branches if so, then reads a byte from a global variable at one address and calls another routine, pushes d2, reads a byte from a second global address and calls the same routine again, pops the saved value into d0, ORs it with d2, and returns.
- `dispatch_input_handler_by_type`: Clears d2 and selects one of three handler addresses into a0 based on the value in d0: if d0 is zero it uses the first address, if d0 equals 8 it uses the second, otherwise (for values 1 through 7) it uses the third.
- `frag_tst_bne_beq_bmi_subq_clr_rts`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then tests the memory at an offset from a4, then branches if the last result was zero, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a4, then clears the memory at an offset from a4, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 384 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_moveq_move_lea_movea_jsr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then loads 0 into d2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then copies d2 to the memory at an offset from a4, then returns.
- `frag_move_ori`: Short code fragment that copies d2 to a fixed memory address, then copies d6 to d1, then merges 102 into d3, then merges 238 into d3.
- `read_joystick_input`: Reads data from the joystick port and the CIAA port.
- `read_joystick_and_mouse_buttons`: Checks two global variables for the value 4; if either matches, reads JOY0DAT to extract directional bits into d2 (bit 3 for bit 1, bit 2 for bit 9, bit 1 for bit 0 of a shifted XOR, bit 0 for bit 8), then reads CIAA_PRA and ORs in the fire button state from bit 7, returning the combined result in d2.
- `decode_input_byte_sequence_to_bitmask`: Loads a pointer to a global buffer of bytes and a lookup table via PC-relative addresses, then sequentially reads up to six bytes from the buffer, using each as an index into the table; if the indexed byte is zero it ORs a corresponding bit (1, 2, 4, 8, or 128) into d2, building a bitmask of matched entries.
- `copy_and_decompress_initialization_data`: Copies 11231 longwords from a chip-memory source into two separate chip-memory destinations simultaneously.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 30479 to d0, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1199 to d0, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies a location in the code to a0, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_moveq_dbra_rts`: Short code fragment that copies 14039 to d0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares a fixed memory address with 34176, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_rts_2`: Short code fragment that compares a fixed memory address with 90336, then branches if the last result was not zero, then returns.
- `compute_sprite_dma_positions_and_swap`: Waits until a global flag is zero, then computes five Y-positions from fields at offsets 0 and 2 of the structure in a5 using nibble extraction and table lookups, stores them as low words and high words (swapped) into a global buffer at offset 106 bytes apart, polls DMACONR bit 6 until clear, sets the flag to 1, swaps two global pointers, and stores an adjusted address in another global.
- `parse_digit_strings_into_table`: Loads a global byte value and a string pointer, then calls a routine to parse the digit string into a destination buffer.
- `update_dual_animation_frame_state`: Calls a table-copy helper twice for two global byte indices, then processes two parallel animation state structures.
- `parse_digit_string_into_table`: Reads bytes sequentially from a string pointer in a2.
- `copy_eight_bytes_from_table_to_strided`: Multiplies d0 by 8, masks to 9 bits, adds a base address to index into a source table, then copies 8 consecutive bytes from that table into the destination pointed to by a1 at offsets 0, 40, 80, 120, 160, 200, 240, and 280, and increments a1 by 1.
- `copy_fourteen_bytes_from_table_to`: Sign-extends d0, multiplies it by 14 using shifts and adds, adds a base address to index into a source table, then copies 14 consecutive bytes from that table into the destination pointed to by a1 at offsets 0, 40, 80, 120, 160, 200, 240, 280, 320, 360, 400, 440, 480, and 520, and increments a1 by 1.
- `increment_sprite_frame_counter`: Loads two data pointers into a4 and a3, checks bit 7 of the status byte at offset 103 in the structure pointed to by a4; if set and the frame counter at offset 112 is not already 15, increments it.
- `frag_bsr_bra`: Short code fragment that calls another routine (4 times in a row), then jumps to another point in the code.
- `process_two_entity_collisions`: Processes collision or interaction between two entity structures at fixed memory locations, writing status bytes through a global output pointer, comparing their vertical separation against 40 pixels and horizontal separation against 32 pixels to set opposing velocity values at offset 70, then checking a facing-direction byte at offset 113 of each entity.
- `frag_moveq_move_cmp_bne_bsr`: Short code fragment that loads 0 into d5, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 1 into d5, then copies the memory at an offset from a3 to d0, then copies the memory at an offset from a3 to d1, then copies the memory at an offset from a3 to d2, then calls another routine.
- `frag_move_moveq`: Short code fragment that copies the memory at an offset from a4 to d0, then copies the memory at an offset from a4 to d1, then copies the memory at an offset from a4 to d2, then loads 0 into d5.
- `setup_blit_sprite_planes`: Computes source addresses from two input coordinates, writes a three-word descriptor into a linked list at a global pointer, then fills five consecutive blit structures in the object pointed to by a6 with source and destination pointers offset by increasing amounts.
- `update_entity_scroll_and_state`: Updates a horizontal position at offset 0 of the entity structure in a4 by adding velocity, acceleration, and a decaying oscillation term from offset 70, clamping it within screen bounds that depend on a global flag.
- `update_entity_state_and_script`: Updates an entity's state by conditionally swapping pointers and calling a subroutine with two different action codes, decrementing a countdown timer at offset 107, then stores a new action code into offset 101 and increments a hit counter in a global table indexed by the action.
- `compute_entity_action_from_tables`: Clears two 16-bit fields at offsets 34 and 38 of the structure in a5, then reads a byte from offset 103 of the entity data in a4 into d4.
- `update_combo_and_lookup_target`: Rotates eight bytes through a field of eight consecutive bytes starting at offset 78 of the structure in a4, shifting in the value from offset 103 and discarding the oldest; increments a counter at offset 114.
- `frag_move_rts_2`: Short code fragment that copies 1 to the memory at an offset from a4, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a4, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a4, then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a4, then returns.
- `frag_tst_beq_cmpi_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was zero, then compares the memory at an offset from a3 with 2, then branches if the last result was zero, then copies 128 to the memory at an offset from a3, then returns.
- `frag_move_sub_bcc_moveq_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then copies the memory at a1 (advancing a1) to d1, then subtracts d1 from d0, then branches if the carry flag is clear, then loads 1 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `check_proximity_and_adjust_position`: Checks type bytes at offsets 104 and 101 of two entity structures in a3 and a4, then computes the horizontal distance between their x-coordinates (offset 0) plus 32; if the distance is less than 64 it reads two bytes from the buffer in a1, adjusts the x-position of the first entity by a signed offset, sets a word at offset 34 of the structure in a5 to 1, and stores the second byte at offset 101 of the first entity.
- `frag_addq_clr_rts`: Short code fragment that adds 2 to a1, then clears the memory at an offset from a4, then returns.
- `frag_eori_rts`: Short code fragment that exclusive-ors 1 into the memory at an offset from a5, then returns.
- `frag_clr_move_addq_rts`: Short code fragment that clears the memory at an offset from a3, then clears the memory at an offset from a4, then copies the memory at an offset from a3 to d0, then adds 1 to d0, then copies d0 to the memory at an offset from a5, then returns.
- `set_directional_offsets_from_flag`: Tests a byte flag at offset 102 of the structure in a4 and stores either 8 or -8 into the word at offset 72 accordingly.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d5, then copies the memory at a1 (advancing a1) to d5, then jumps to another point in the code.
- `update_entity_velocity_and_counters`: Checks a global word; if zero, selects one of two tables based on a byte at offset 98 of the structure in a4, then increments a word entry in that table indexed by a value derived from d4 minus 15.
- `test_proximity_between_entities`: Computes the difference between two 16-bit coordinate values from offsets 0 and 2 of the structure in a3, storing results in d6 and d7.
- `test_proximity_threshold_between_entities`: Reads two bytes from the buffer in a0 (or bytes at offsets 2 and 3 if the byte at offset 102 of the structure in a3 is nonzero), sign-extends them, subtracts coordinates in d0 and d1 to compute absolute differences, then branches to another routine if either difference is 16 or greater; otherwise it returns.
- `initialize_entity_from_sprite_index`: Stores d4 as a byte at offset 101 of the structure in a3, then quadruples it to form a word index into a pointer table loaded from offset 16 of that structure.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a4 (2 times in a row), then copies 88 to the memory at an offset from a4, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_moveq_move_ext_beq_tst_neg_rts`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d0, then sign-extends d0, then branches if the last result was zero, then tests the memory at an offset from a4, then branches if the last result was zero, then negates d0, then copies d0 to the memory at an offset from a4, then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_ext_asl_rts`: Short code fragment that loads 0 into d0, then copies the memory at a1 (advancing a1) to d0, then sign-extends d0, then shifts d0 left by 4, then copies d0 to the memory at an offset from a4, then returns.
- `frag_moveq_move_addq_andi_suba_rts`: Short code fragment that loads 0 into d0, then copies the memory at a1 to d0, then adds 1 to d0, then masks d0 with 255, then subtracts d0 from a1, then returns.
- `frag_cmpi_beq_subq_rts`: Short code fragment that compares the memory at an offset from a4 with 1, then branches if the last result was zero, then subtracts 3 from a1, then returns.
- `frag_clr_move_addq_rts_2`: Short code fragment that clears the memory at an offset from a3, then clears the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then adds 1 to d0, then copies d0 to the memory at an offset from a5, then returns.
- `frag_move_addq_bpl_moveq_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then adds 8 to d0, then branches if the last result was not negative, then loads 127 into d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_move_rts_4`: Short code fragment that copies 32 to the memory at an offset from a5, then returns.
- `frag_move_tst_beq_clr_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then tests a fixed memory address, then branches if the last result was zero, then copies d0 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_eori_andi_or_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then exclusive-ors 192 into d0, then masks d0 with 192, then merges a location in the code into d0, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_move_eori_andi_or_bne_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then exclusive-ors 192 into d0, then masks d0 with 192, then merges a location in the code into d0, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
- `queue_copper_display_list_entries`: Reads a table of entries (count, line count, source pointer) from a global pointer selected by a flag, and for each entry writes five sets of Copper-list move instructions into a buffer pointed to by a6 at offsets 80, 84, 88, 100, and 102.
- `update_sprite_and_set_dma`: Updates an entity's position at offset 20 of its structure by adding a scaled value, checks four sub-positions for occupancy via a proximity routine, then increments a scroll counter at offset 4A (capped at 384) and selects a sprite graphics table based on flags.
- `update_entity_proximity_and_state`: Calls a proximity-check routine between two entity structures in a4 and a3, and if the carry is clear stores the resulting deltas into offsets 6 and 8 of a third structure in a5 along with constants at offsets 10 and 12.
- `copy_tile_data_to_scratch`: Computes a source address from a lookup table indexed by coordinates derived from the input data, then copies a block of word-aligned tile data to a scratch buffer at a fixed address using a loop.
- `frag_movea_move_adda`: Short code fragment that copies a fixed memory address to a2, then copies d0 to the memory at a2 (advancing a2), then copies d1 to the memory at a2 (advancing a2), then copies a1 to the memory at a2 (advancing a2), then copies a2 to a fixed memory address, then adds a location in the code to a1.
- `queue_blit_descriptors`: Sets up five copper-list entries in a structure pointed to by a6, writing blit control words at offsets 64, 66, 70 and dimension values at offsets 96-102 from the incoming parameters, then queues four successive blit descriptors (source pointer, destination pointer, dimensions) by advancing source and destination pointers by fixed strides between each entry.
- `queue_blit_with_bpl_wait`: Waits for bit 6 of the DMACON register to clear, then stores a blit command into the structure at a6 with offsets 64 through 102 set from registers d0, d1, d3 and address registers a0/a1.
- `queue_four_blit_commands`: Waits for bit 6 of DMACON to clear, stores initial blit parameters into the structure at a6 (offsets 64 through 102 from d0, d1, d3 and a0/a1), then issues three more blit commands after each wait, advancing a0 by a2 and a1 by a3 between them.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (lea.l) and then falls through into the code that follows, with no return of its own.
- `compare_nibble_arrays_adjust`: Loops 16 times over two arrays of 48 words each (source at a0, destination table at a global address).
- `copy_swap_and_compare_arrays`: Copies 8 longwords from a0 and 8 longwords from a global table into a scratch buffer at a fixed address with interrupts masked.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (negx.b) and then falls through into the code that follows, with no return of its own.
- `probe_chip_memory_regions`: Calls a helper routine three times with chip memory addresses at offsets a fixed address, a fixed address and a fixed address.
- `verify_chip_memory_pattern`: Clears two global longwords and a status word, writes magic values a fixed address and a fixed address to the buffer pointed to by a global pointer (at offsets 0 and 32).
- `frag_lea_movea_move_clr_cmpi_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a0 to a1, then copies 12345 to the memory at a0, then clears the memory at a1, then compares the memory at a0 with 12345, then returns.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a location in the code, then branches if the last result was zero, then returns.
- `compute_entity_animation_frame_index`: Checks two status bytes at offsets 113 of the structure in a4 and 37 of the structure in a5, exiting early if either is nonzero or if the byte at offset 101 of a4 is 14 or greater.
- `frag_moveq_tst_bne_bra`: Short code fragment that loads 4 into d2, then tests the memory at an offset from a4, then branches if the last result was not zero, then loads 5 into d2, then jumps to another point in the code.
- `decrement_entity_timer_with_conditions`: Checks the type byte at offset 104 of the structure in a4 and a global variable for value 12, then reads the x-coordinate at offset 0 to test whether it falls between 48 and 223; based on these conditions it selects a timer value from offset 96 or computes one via another routine, masks it with 15, adds 15, subtracts 1, and stores the result back at offset 96 of the structure.
- `frag_moveq_cmpi_bcc_bsr_andi_addi_subq`: Short code fragment that loads 2 into d2, then compares the memory at an offset from a5 with 1, then branches if the carry flag is clear, then loads 3 into d2, then calls another routine, then masks d7 with 7, then adds 15 to d7, then subtracts 1 from d7, then copies d7 to the memory at an offset from a4, then returns.
- `index_bitplane_pixel_byte`: Computes a byte offset by combining fields from two structures: extracts the low nibble of a word at offset 42 of a5, adds it to the value at offset 30 shifted left by 4, doubles that sum, then adds the byte at offset 104 of a4 shifted left by 4.
- `decrement_byte_with_borrow`: Reads a word from offset 42 of a5, multiplies it by 254 using shifts and subtraction to produce a 16-bit result, then subtracts the high byte from the low byte.
- `decompress_rnc_chunk`: Validates an RNC magic signature, reads compressed and uncompressed sizes from the chunk header, then aligns pointers and copies any trailing bytes onto a stack buffer.
- `parse_bit_table_2`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream_2`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `build_huffman_tree_nodes`: Iterates over a buffer to match bytes against a running value, writing masks, shifted values, and node properties into a destination array to build a tree structure.
- `wait_dma_then_reset_cia_timer_a`: Polls the DMA control register until bit 6 clears, then calls a disk DMA transfer routine.
- `process_disk_dma_transfer`: Configures DMA registers for a disk operation, calculating sector offsets and lengths.
- `probe_three_drive_units_3dgalax`: Initializes a mask in d5, probes three selected drive lines, sets each corresponding bit when the serial result is negative, and returns the mask in d0.
- `frag_moveq_bsr_addx_dbra_rts`: Short code fragment that loads 31 into d3, then loads 0 into d0, then calls another routine, then adds d2 and the extend flag to d2, then adds d0 and the extend flag to d0, then loops back while counting down d3, then returns.
- `frag_moveq_bclr_move_btst_seq_bset_rts`: Short code fragment that loads 255 into d1, then clears bit d4 of d1, then copies d1 to a fixed memory address, then tests bit 5 of a fixed memory address, then sets d2 if the last result was zero, then sets bit d4 of d1, then copies d1 to a fixed memory address, then returns.
- `retry_disk_sector_write_verify`: Retries up to two times writing disk sectors: for each sector it writes an MFM sync pattern (long word a fixed address followed by data mark 17545) into a buffer at offset 1024 from the base pointer stored at offset -24 of the structure in a6, then calls subroutines to encode and DMA-transfer the sector data.
- `configure_disk_dma`: Initializes disk DMA control registers and path/length parameters, then loops to poll a status flag while managing a counter, writing specific values to hardware registers to enable DMA channels and check joystick or disk status.
- `loop_write_memory_block`: Loops a fixed number of times, writing a constant word to a memory address and calling other routines.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_disk_track_sector_loop`: Loops over disk tracks indexed by a counter at offset negative-8 from a6, computing a buffer address by multiplying the index by 1088 decimal and adding it to a base pointer.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `extract_high_byte_pair`: Calls another routine to get a 32-bit value from the structure at offset 8 of a5, splits its bytes into the low word, the second byte and the upper word fields in d1 to d3, and sets the condition codes from comparing the upper byte to 255.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_pattern`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `decode_512_byte_sector_3dgalax`: Combines alternating bits from two source halves separated by 512 bytes into 128 destination longwords while preserving d0 through d3 and a0 through a2.
- `loop_clear_flag_bitwise_mix`: Derives a loop count from d0 shifted right by two, calls two routines on each pass until the counter wraps past zero, calls the same two routines once more, and returns with d0 and d1 unchanged.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read_3dgalax`: Programs disk DMA, encoding, synchronization, source pointer, and interrupt registers, halves d0, sets its start bit, writes disk length twice, and returns.
- `poll_disk_status_and_clear_interrupt`: Calls a wait routine with argument 2500 decimal, then tests bit 1 of offset 31 from the custom chip base address.
- `frag_move_tst_bpl`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `update_table_entry_with_difference_loop`: Calls another routine, reads a word from a global table indexed by a value at offset -36 of the structure in a6, conditionally calls another routine if that word is negative, computes the absolute difference between half of d2 and half of the table value, loops calling a third routine once per unit of difference, then writes d2 back into the table entry.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `toggle_ciab_port_b_bit_zero`: Calls a routine that builds an input byte from CIAB port B, then if the returned sign flag is clear it clears bits 0 and 1 of the byte in d0.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `mask_input_byte`: Builds a byte from the CIAB port B register, clears one bit selected by a word stored 36 bytes before a6, optionally clears bit 2 when a table entry is odd, and returns that byte combined with the high word of d0 and the low word of d1.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_bsr_clr_rts`: Short code fragment that copies 9984 to the status register, then calls another routine (2 times in a row), then clears the memory at an offset from a5 (2 times in a row), then returns.
- `frag_clr_rts_3`: Short code fragment that clears the memory at an offset from a5 (2 times in a row), then returns.
- `frag_bsr_bra_2`: Short code fragment that calls another routine (5 times in a row), then jumps to another point in the code.
- `clear_global_state_and_call_init`: Calls a routine, clears a word at an absolute address, then zeroes two pairs of longword and word fields at consecutive global addresses using pointer increments.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `run_input_loop_and_clear_buffer`: Calls several routines in sequence, sets a global variable to 36746, then enters a loop that reads input, processes it through multiple subroutines, adjusts a cursor index by plus or minus 4 within bounds of 0 to 8, and exits when bit 7 of the input is set; after the loop it clears a block of 869 longwords starting at a global variable to zero.
- `update_checksum_and_xor_globals`: Calls a routine, then computes an index from the low nibble of a global variable and uses it to add two values from a table into that variable.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 1999 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_move_lsr_bchg_rts`: Short code fragment that copies an address to a fixed memory address, then copies 127 to a fixed memory address, then copies 17 to a fixed memory address, then copies 129 to a fixed memory address, then copies 14187 to d7, then copies d7 to a fixed memory address, then shifts d7 right by 8, then copies d7 to a fixed memory address, then flips bit 1 of a fixed memory address, then returns.
- `frag_tst_beq_bsr_move_st_rts_sf`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies 255 to a fixed memory address, then sets a fixed memory address to all ones, then returns, then clears a fixed memory address, then copies 255 to a fixed memory address, then calls another routine, then returns.
- `frag_move_tst_addq_btst_bne_movem_bsr_r`: Short code fragment that copies 8192 to a fixed memory address, then tests a fixed memory address, then adds 1 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns from the exception.
- `set_cia_timer_b_from_division`: ORs bit 6 into d0, stores the result in a global word, then divides the constant an address decimal by that value using unsigned division.
- `initialize_audio_pointer_table_and_dma`: Stores a base address into a global pointer, then scans 127 bytes from offset 952 of that structure to find the largest value.
- `frag_sf_lea_clr_move_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0 (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `tick_frame_counter_and_dispatch`: Tests a global byte flag and returns if zero, otherwise increments a frame counter at another global byte and compares it against a threshold stored in a nearby global; when the counter reaches or exceeds the threshold it is cleared.
- `initialize_audio_channels_from`: Loads addresses for four hardware audio channel registers (AUD0LCH through AUD3LCH) into a5 and corresponding descriptor pointers into a6, then calls a routine four times to set up each channel; afterward it reads a byte count from a data block, computes a size by shifting left 8 then left 2 and adding another word, clears a global word, and calls another routine for each of the four audio channels.
- `start_audio_dma_channel_three_transfer`: Reads a signed byte from a global; if non-negative it uses it as an index to load audio parameters including period, length, and data address from lookup tables.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 1 into d1, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d1, then returns.
- `update_sprite_dma_and_play_samples`: Reads a sprite descriptor from a table indexed by an offset, computes its DMA fetch width and control word, writes those into a linked list node via a5, and ORs the DMA control bits into a global variable.
- `calls_subroutine_and_falls_through`: Calls another routine via a jump, then falls through into subsequent code without an explicit return instruction.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `stores_word_in_infinite_loop`: Repeatedly stores a 16-bit value from register D3 into offset 384 of the structure pointed to by A3 in an unconditional infinite loop with no exit path.
