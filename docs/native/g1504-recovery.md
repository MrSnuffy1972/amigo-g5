# Game 1504 (dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01504). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (915188 top-level bytes in 22 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 19 raw-word lines |
| Functions named and described | pass, 265 of 265 named (0 author symbols), 265 of 265 described (22 by rule, 175 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1655 of 1655 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 700564 bytes, 81 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6135 of 6135 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 39483 |
| code | 9712 |
| data | 820417 |
| padding | 8 |
| unused | 45568 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:bootblock | 1 | 20 | 2 |
| logged disk load from Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf boot-block load | 1 | 196 | 35 |
| logged disk load from Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf boot-block load | 1 | 357 | 48 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 691 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1392 | 70 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 54 | 4 |
| Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 242-289 (bytes 123904-148480)#unpacked (raw code file, load address unknown) | 1 | 638 | 16 |
| Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 297-341 (bytes 152064-175104)#unpacked (raw code file, load address unknown) | 1 | 691 | 22 |
| Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 352-458 (bytes 180224-235008)#unpacked (raw code file, load address unknown) | 1 | 937 | 19 |
| Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 1100-1372 (bytes 563200-702976)#unpacked (raw code file, load address unknown) | 1 | 1152 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: custom-format (non-DOS) disk, 1669 non-empty blocks: matched against track-loaded segments
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: the boot block reads 19968 bytes from disk offset 253952 to an address (found statically); recovered as a unit
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: the boot block reads 17408 bytes from disk offset 236544 to an address (found statically); recovered as a unit
- runtime segment an address: 661 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 948 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 47 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: 2 logged loads cover 37376 bytes of the image
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 2-8 (bytes 1024-4608) outside the filesystem hold data, not code (opcode density 0.039, entropy 6.87)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 10-235 (bytes 5120-120832) hold 1 packed streams (IMP: File Imploder) found by scanning, 99% of the bytes
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 242-289 (bytes 123904-148480) hold a IMP: File Imploder stream (24576 -> 113460 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 242-289 (bytes 123904-148480)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 297-341 (bytes 152064-175104) hold a IMP: File Imploder stream (23040 -> 209510 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 297-341 (bytes 152064-175104)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 352-458 (bytes 180224-235008) hold a IMP: File Imploder stream (54784 -> 177594 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 352-458 (bytes 180224-235008)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1067-1098 (bytes 546304-562688) outside the filesystem hold data, not code (opcode density 0.013, entropy 7.09)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1100-1372 (bytes 563200-702976) hold a IMP: File Imploder stream (139776 -> 200000 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 1100-1372 (bytes 563200-702976)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1375-1405 (bytes 704000-719872) hold a IMP: File Imploder stream (15872 -> 12960 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1408-1480 (bytes 720896-758272) hold a IMP: File Imploder stream (37376 -> 39240 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1485-1535 (bytes 760320-786432) hold a IMP: File Imploder stream (26112 -> 60160 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1540-1557 (bytes 788480-797696) hold a IMP: File Imploder stream (9216 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1562-1580 (bytes 799744-809472) hold a IMP: File Imploder stream (9728 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1584-1604 (bytes 811008-821760) hold a IMP: File Imploder stream (10752 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1606-1626 (bytes 822272-833024) hold a IMP: File Imploder stream (10752 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1628-1647 (bytes 833536-843776) hold a IMP: File Imploder stream (10240 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1650-1667 (bytes 844800-854016) hold a IMP: File Imploder stream (9216 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1672-1686 (bytes 856064-863744) hold a IMP: File Imploder stream (7680 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1694-1710 (bytes 867328-876032) hold a IMP: File Imploder stream (8704 -> 17196 bytes)
- dyna blaster (1991)(hudson soft)[cr vf][t +11 znt]/Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf: blocks 1716-1741 (bytes 878592-891904) hold a IMP: File Imploder stream (13312 -> 41760 bytes)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 20 bytes, added as run-time units
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts
- 4 never-loaded region(s), 700564 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 270336 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_dma_and_copy` (Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf boot-block load +an address to an address (17408 bytes)): Sets up DMA and interrupt control registers, writes specific values to CIAB_PRB, modifies a bit in CIAA_PRA, and copies a block of memory from one location to another using a loop. Kind: disk hardware check. Pass path: The routine initializes DMA and copies data, but the presence of CIAB_PRB manipulation and a call to an unresolved jumptable suggests a hardware-based check (likely track or sync validation). If the check passes, execution continues normall.
- `fetch_byte_and_branch_2` (Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf boot-block load +an address to an address (17408 bytes)): Clears register d1, loads a byte from the address in a0 into d2, and performs a relative branch to another routine. Kind: disk hardware check. Pass path: the branch taken when CIAB_PRB matches expected value, likely skipping a reset or error handler.

## Functions


### Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:bootblock

- `execute_boot_sequence`: Performs several library calls to configure hardware, copies a block of data to a destination, and then performs a second sequence of hardware configuration and a jump to a new address.
- `set_boot_vector_and_jump`: Stores a longword value into a memory location, writes a byte to another memory location, and performs a long jump to a specific address.

### logged disk load from Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf boot-block load

- `copy_data_block_2`: Compares a value in a0 to a destination address, then enters a loop that copies 4-byte words from a0 to a1 while decrementing a counter in d0 until the counter reaches zero, otherwise it branches to another routine.
- `copy_block_and_validate_checksum`: Copies a block of data from a source to a destination using a loop that decrements a counter by four each iteration, then performs a bitwise validation check on the copied data before jumping to another routine.
- `decrement_and_jump_indirect`: Decrements a 16-bit value in d6, copies it to d3, loads a pointer into a6 from a relative offset, and performs an indirect jump using the address in a4.
- `store_byte_and_branch`: Stores a byte from d6 into the address pointed to by a2, then loads a pointer into a6 from a relative offset and branches to another location.
- `branch_on_d6_status_2`: Tests the byte in d6 and branches to one of two locations depending on whether the byte is zero or not.
- `jump_to_indirect_address`: Sets d4 to 3, loads a value into a6 from a relative offset, and jumps to the address contained in a4.
- `increment_and_branch`: Adds 6 to d6 and then branches to another location.
- `indirect_jump_via_register`: Loads a value into d4 and performs an indirect jump using the address in a4.
- `prepare_jump_parameter`: Sets d4 to 16 and performs a relative branch.
- `copy_and_validate_boot_data`: Copies a block of data from a source address to a destination address using a loop, then performs a bitwise validation check on the data before executing an indirect jump to a location specified in a table.
- `compare_and_jump_indirect_multi`: Compares a byte in d6 to 6 and branches if it is less than 6, otherwise it branches to a specific location if d6 is 6, or loads a pointer into a6 from a relative offset and performs an indirect jump using the address in a5.
- `load_pointer_and_jump`: Loads a pointer into a6 from a relative offset and performs an indirect jump using the address in a5.
- `branch_on_d6_value`: Compares d6 to 2 and branches if it is less than 2 or equal to 2, otherwise it loads a pointer into a6 from a relative offset, sets d4 to 1, and performs an indirect jump using the address in a4.
- `prepare_jump_via_a4`: Sets register d4 to 2 and performs an indirect jump using the address in a4.
- `load_d3_and_branch`: Loads the value 3 into d3 and branches to another routine.
- `test_d6_and_branch`: Loads 1 into d3, tests d6, and branches to another routine if d6 is zero, otherwise it branches to another routine.
- `branch_on_d6_status`: Tests d6 and branches to another routine if zero, otherwise it loads a pointer into a6 from a relative offset and branches to another routine.
- `branch_on_status`: Tests the value in d6 and branches to one of two locations.
- `compare_byte_and_jump_indirect`: Compares a byte in register d6 to three and, if the value is three or greater, loads a pointer from a relative offset into register a6 and performs an indirect jump via register a5.
- `compare_and_jump_indirect`: Compares a byte in d6 to 3 and branches if it is less than 3, otherwise it loads a pointer into a6 from a relative offset and performs an indirect jump using the address in a5.
- `compare_and_jump`: Compares d6 to 3 and branches if it is less than 3, otherwise it loads a pointer into a6 and performs an indirect jump using the address in a4.
- `add_and_branch_relative`: Adds the word in d6 to d3, loads a pointer into a6 from a relative offset, and branches to another location.
- `set_jump_parameters`: Tests d6 and, if zero, sets d4 to 7 and d2 to 2 before branching.
- `setup_jump_table`: Sets d4 to 8, sets d2 to 130, loads a pointer into a6 from a relative offset, and performs an indirect jump using the address in a4.
- `loop_and_push_bytes`: Adds d2 to d6, calculates an address using a6, and enters a loop that pushes bytes from two different locations onto the stacks of a6 and a2 until a counter in d3 reaches zero.
- `load_d3_and_branch_2`: Loads the value 7 into d3 and branches to another location.
- `load_d3_and_branch_alt`: Loads the value 4 into d3 and branches to another location.
- `compare_d6_and_branch`: Loads 2 into d3, compares d6 to 1, and branches to another routine if d6 is less than 1, otherwise it branches to another routine if d6 is 1, or loads 3 into d3 and branches to another routine.
- `clear_d6_and_branch`: Clears d6 and branches to another location.
- `loop_and_shift_d5`: Shifts d5 left by 1, branches if the result is 0, otherwise it performs a rotate through carry on d6, decrements d4, and loops if d4 is not 0 before performing an indirect jump using the address in a6.
- `process_memory_block`: Compares a1 and a0, and if they are not equal, moves a longword from the address in a0 to a location at offset 448 of the structure in a3, performs a longword rotate through carry, and branches to another routine.
- `copy_and_process_bytes`: Copies a block of bytes from one memory location to another, then iterates through a source buffer to perform conditional byte pushes and updates a structure at offset 384.
- `push_byte_and_jump`: Stores a byte from d0 to the location pointed to by a2 decremented by 1, writes 33248 to offset 150 of the structure in a4, writes 49152 to offset 154 of the structure in a4, and performs an indirect jump using an address loaded from a table into a2.
- `copy_bytes_to_stack_and_table`: Enters a loop that pops two bytes from a source, pushes the second byte onto the stack pointed to by a2, and when the counter in d2 reaches zero, writes the last byte to an offset of a4, then branches.
- `fetch_byte_and_branch`: Clears d1, fetches a byte from the location pointed to by a0 and decrements a0, then performs a relative branch.

### logged disk load from Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf boot-block load

- `initialize_dma_and_copy`: Sets up DMA and interrupt control registers, writes specific values to CIAB_PRB, modifies a bit in CIAA_PRA, and copies a block of memory from one location to another using a loop.
- `copy_memory_block`: Calculates the difference between two addresses and compares a pointer to a third address, then loops to copy 4-byte words from the source to the destination until a counter reaches zero.
- `copy_and_reorganize_data`: Copies a block of 4-byte words from one memory location to another using a loop, then performs a series of bitwise operations and comparisons on the data before executing an indirect jump through a table.
- `execute_indirect_jump`: Decrements d6, moves it to d3, loads a pointer into a6 from a relative offset, and performs an indirect jump using the address in a4.
- `store_and_loop`: Stores a byte from d6 into the address pointed to by a2, loops based on the value in d3, loads a pointer into a6 from a relative offset, and performs a relative branch.
- `test_and_branch`: Tests a byte in d6 and branches if it is zero or performs a relative branch otherwise.
- `load_jump_target`: Loads a constant value of 3 into a register and jumps to an address stored in a table located at a relative offset from the program counter.
- `increment_d6_and_branch`: Adds 6 to d6 and branches to another routine.
- `execute_indirect_jump_2`: Loads 10 into d4, loads a pointer into a6 from a relative offset, and performs an indirect jump using the address in a4.
- `set_d4_and_branch_2`: Sets d4 to 16 and branches to another location.
- `reorganize_and_dispatch_data`: Copies a block of data from one memory location to another using a loop, then performs a series of comparisons and conditional branches on the data to determine a jump target, eventually performing an indirect jump to a value from a table.
- `compare_and_jump_2`: Compares a byte in d6 to 6, then branches if it is less than 6 or equal to 6, otherwise it loads an address into a6 and performs an indirect jump using the address in a5.
- `load_address_and_jump`: Loads an address into a6 from a relative offset and performs an indirect jump using the address in a5.
- `branch_on_byte_value`: Compares a byte in d6 to 2, then branches if it is less than 2 or equal to 2, otherwise it loads an address into a6 and performs an indirect jump using the address in a4.
- `prepare_and_dispatch_indirect_jump`: Loads the value two into a register and performs an indirect jump using the address stored in a register.
- `load_d3_and_jump`: Loads 3 into d3 and branches to another routine.
- `test_and_branch_conditionally`: Loads the constant one into register d3, tests the value of register d6, and branches to one of two different locations depending on whether d6 is zero.
- `branch_on_byte_zero`: Tests a byte in d6 and branches to another routine if the byte is zero, otherwise it loads an address into a6 from a relative offset and performs an unconditional branch.
- `test_d6_and_branch_2`: Tests the byte in d6 and branches to another location if it is zero, otherwise it branches to another location.
- `branch_on_byte_comparison`: Compares a byte in register d6 to three; if the value is less than three, it branches to another routine, otherwise it loads a pointer from a relative offset into register a6 and performs an indirect jump using the address in register a5.
- `jump_if_d6_not_low`: Compares d6 to 3 and branches if it is less than 3, otherwise it loads a pointer into a6 and performs an indirect jump using the address in a5.
- `jump_based_on_d6`: Compares d6 to 3, and if d6 is less than 3, branches to another routine, otherwise it loads 8 into d4, loads 10 into d3, loads a pointer into a6 from a relative offset, and performs an indirect jump using the address in a4.
- `add_and_branch_2`: Adds the value in d6 to d3, loads an address into a6 from a relative offset, and performs a relative branch.
- `set_jump_registers`: Tests d6 and, if zero, sets d4 to 7 and d2 to 2 before branching to a different location than R4.
- `prepare_indirect_jump`: Loads a constant value into a register, sets a pointer to a location relative to the program counter, and performs an indirect jump using the address in a register.
- `transfer_data_loop`: Adds the value in d2 to d6, sets a6 to the sum of a2 and d6, copies a byte from the location pointed to by the new a6 into the location pointed to by a2, and loops using d3 until it reaches zero before branching to another location.
- `set_d3_and_branch`: Sets d3 to 7 and branches to another routine.
- `set_d3_and_branch_alt`: Sets d3 to 4 and branches to another routine.
- `select_d3_value`: Sets d3 to 2, then compares d6 to 1; if d6 is less than 1, it returns, otherwise if d6 is 1 it returns, otherwise it sets d3 to 3 and branches.
- `clear_register_and_branch`: Clears register d6 and performs a relative branch to another routine.
- `iterates_and_jumps_via_pointer`: Shifts a longword left by one bit and, if the result is not zero, performs a bitwise rotation on a 16-bit value and decrements a counter to repeat the loop; otherwise, it jumps to the address stored in a register.
- `copy_and_modify_data`: Compares a1 and a0, and if they are not equal, it loads a longword from the address in a0 into d5, writes the word in d4 to offset 384 of a3, performs a longword rotation with a carry, and branches.
- `copy_and_dispatch_bytes`: Copies a block of bytes, then processes a second buffer by checking bytes against two constants and performing conditional stack pushes and structure updates.
- `save_byte_and_dispatch_task`: Stores a byte from a register onto the stack via a pointer in a second register, writes two 16-bit values to offsets 150 and 154 of a structure pointed to by a fourth register, and performs an indirect jump to a location retrieved from a table.
- `copy_bytes_decrementing`: Copies bytes from a source pointed to by a0 into a destination pointed to by a2, stores the first byte in d2 into a word at offset 384 of a structure in a4, and loops while d2 is not zero before branching to another location.
- `fetch_byte_and_branch_2`: Clears register d1, loads a byte from the address in a0 into d2, and performs a relative branch to another routine.
- `process_pixel_data`: Processes pixel data by shifting and masking values from input buffers, storing results to output locations, and managing memory block copies.
- `conditional_call_logic`: Sets d4 to 14 and d1 to 5, calls another routine, and if the carry flag is not set, sets d1 to 14, calls another routine, adds d0 to d4, and branches to another location.
- `call_and_set_registers_on_carry_clear`: Calls another routine and, if the carry flag is clear, sets registers d1 and d4 to 1 before branching to another location; otherwise, it branches to another location.
- `call_and_set_d1_d4`: Calls another routine, and if the carry flag is not set, sets d1 to 2, sets d4 to 3, and branches to another location.
- `call_and_set_registers`: Calls another routine, and if the carry flag is not set, sets d1 to 4, sets d4 to 7, and branches; otherwise it returns.
- `calculate_array_index_and_set_parameters`: Calculates a value by adding a constant to a result from another routine, then compares this value against a threshold to set two registers and call another routine or branch based on the carry flag.
- `branch_on_carry`: Calls another routine, then branches if the carry flag is set; otherwise it sets d1 to 5, sets d2 to 0, and performs a relative branch.
- `indexed_copy_loop`: Sets d1 to 14 and d2 to 544, calls another routine, adds d2 to d0, loads a pointer into a3 using a1 and d0, copies a byte from the location pointed to by a3 into the location pointed to by a1, and loops using d4 before branching to another location.
- `process_d6_and_d0`: Decrements d7 and loops back if it is not zero, otherwise it sets d7 to 16, moves d6 to d0, shifts d6 left by 16 bits, swaps the high and low words of d6, loads a word from the location pointed to by a2 decremented by 1 into d6, swaps the high and low words of d6, shifts d0 right by 1 bit, and returns.
- `tiny_lsr_rts`: Small routine of 2 instructions that shifts d6 right by 1, then returns.
- `lookup_table_masked_value`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.
- `disable_interrupts_and_dma`: Disables all DMA channels and all interrupts by writing specific values to the DMA control and interrupt enable registers, restores the processor registers from the stack, and performs a long jump to a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_display_and_idle_loop`: Sets up interrupt and DMA control through a sequence of custom register writes and helper calls, then waits on a status value in an endless loop.
- `bulk_memory_copy`: Copies 2560 words from a source to a destination, calls another routine, then copies 9216 words from two different sources into two different destinations, and finally branches to another routine.
- `or_combine_bitplane_rows`: Combines five source bitplane rows with a bitwise OR over two rectangular regions and writes the combined word into five destination bitplanes at fixed row offsets.
- `write_split_pointer_entries`: Writes four pairs of split high and low address words into two pointer tables, advancing each source address by a fixed step.
- `scale_palette_and_increment_counter`: If a specific global word is not all ones, it loads two pointers into a0 and a1, then checks a global word; if it is not sixteen, it increments that word and branches, otherwise it calls another routine.
- `scale_palette_twice_and_increment`: If a specific global word is not all ones, it loads two pointers into a0 and a1, calls another routine, increments a global word, and then reloads the pointers and sets d7 to thirty-one.
- `scale_palette_block_down`: When the fade counter is nonzero it decrements the counter and writes a block of colour words, each nibble multiplied by the counter and divided by sixteen.
- `program_blitter_registers`: Waits while the blitter busy bit is set, writes its control, mask and address registers from fixed values and one argument, and sets the blit size.
- `program_blitter_secondary_setup`: Waits for the blitter to be idle, writes its control, mask and address registers from a different set of fixed constants, and starts a block of a given size.
- `program_blitter_modulo_setup`: Waits for the blitter to be idle, programs its control, mask, modulo and address registers from fixed constants, and starts a block operation.
- `advance_blit_script_entry`: Counts down a delay and, when it expires, reads the next three-part entry from a command table and programs the blitter with its values.
- `advance_blit_script_entry_2`: Decrements a global word and, if it reaches zero, increments it by four, adds twenty to another global word, reads a word from a table at an offset, and if the word is not all ones, loads a long value from a pointer and decrements the second global word.
- `animate_offsets_and_blit`: Advances a tick counter, toggles a phase value every sixth tick, steps a second value at intervals, and programs blitter registers from offsets computed off the phase.
- `reprogram_blit_from_offset`: Waits for the blitter to be idle, then reprograms its address, modulo and size registers from a stored offset and fixed constants.
- `update_table_index_and_counter`: Decrements a 16-bit counter in a global variable and, when it reaches zero, reloads four words from a table into other global variables and updates a second counter.
- `cycle_four_entry_table_index`: Decrements a countdown and, when it expires, advances a four-entry index modulo four and reloads two table words from that entry.
- `update_table_index_and_counter_2`: Decrements a 16-bit counter in a global variable and, when it reaches zero, reloads five words from a table into other global variables and updates a second counter.
- `initialize_graphics_data`: Initializes multiple graphics-related data structures with various constants and computed values, then returns.
- `update_quad_index_table_2`: Decrements a global 16-bit counter and, if it reaches zero, increments a 4-entry index counter masked to 3, then updates two global variables by reading values from a table using that index.
- `advance_channel_tables_and_blit`: Advances the channel table steppers and accumulated offsets when their countdowns expire, calls the stored routine, then waits for the blitter and programs two blit operations.
- `advance_table_index_and_reload`: Counts down a timer and, when it expires, advances a two-bit index and reloads a table value and the timer.
- `read_debounced_port_nibble`: Reads a CIA port several times until the input is stable, then looks up a six-bit value in a table using the low four bits of the reading and returns it with a flag bit.
- `write_cia_port_bits`: Sets a control bit and a two-bit selector in a CIA port register from its argument, then returns the inverse of the low six bits.
- `acknowledge_pending_interrupt_bits`: Reads the interrupt request register and, when bit 4 is set, updates a global variable by adding a constant to it and writes a value to a custom register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_bne_lea_bsr_move_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65502 to the memory at an offset from a2, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bne_lea_bsr_move_jmp_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65502 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a1, then copies a0 to a2, then copies 67 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `read_joystick_fire_button_status`: Loads a lookup table address via PC-relative LEA into a5, reads a word at offset 12 of the structure in a6, masks it with 771, folds the high bits into the low byte to index the table, and fetches a byte from that table.
- `frag_move_jsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies 4020 to a fixed memory address, then calls another routine, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `wait_vpos_scan_joystick`: Clears a 16-bit global variable and writes 8 to an adjacent byte, then loops up to 512 times reading the vertical position from the custom chip's VPOSR register.
- `frag_btst_bne`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero.
- `frag_btst_beq_addi_tst_bne_move_bra`: Short code fragment that tests bit 10 of the memory at an offset from a6, then branches if the last result was zero, then adds 257 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then copies an address to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_move_moveq_lea_bsr_bra`: Short code fragment that copies an address to a fixed memory address, then loads 1 into d0, then loads 21 into d1, then loads the address of a fixed memory address into a0, then calls another routine (3 times in a row), then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_move_moveq_lea_bsr_jmp`: Short code fragment that copies an address to a fixed memory address, then loads 22 into d0, then loads 5 into d1, then loads the address of a fixed memory address into a0, then calls another routine (4 times in a row), then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_move_moveq_lea_bsr_jmp_2`: Short code fragment that copies an address to a fixed memory address, then loads 76 into d0, then loads 21 into d1, then loads the address of a fixed memory address into a0, then calls another routine (4 times in a row), then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `initialize_display_and_load_resources`: Calls an initialization routine, sets the copper wait value at offset 154 of the structure in a6 to 32767 and the bit-mask at offset 150 to 15, then tests a global byte and conditionally stores a pointer and changes the copper wait to 49168.
- `frag_lea_bra_5`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `initialize_audio_system_2`: Sets up audio channel state and configures copper list pointers while managing display line pacing and interrupt handling.
- `frag_move_moveq_lea_bsr_jmp_3`: Short code fragment that copies an address to a fixed memory address, then loads 100 into d0, then loads 23 into d1, then loads the address of a fixed memory address into a0, then calls another routine (4 times in a row), then jumps to another point in the code.
- `wait_for_flag_configure`: Polls a custom chip register and waits for a specific byte value, then configures DMA and interrupt registers, calls two other routines, and jumps to a routine address.
- `step_counter_with_raster_waits`: Sets a shared byte to fifteen and a shared word to 255, then steps a counter up to seventeen.
- `pace_display_lines_with_countdown`: Repeats two routine calls per pass while decrementing a shared word until it drops below zero, then resets that word to zero.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `scale_thirty_two_colour_words`: Scales thirty-two colour words by a counter value, multiplying each nibble by the counter and dividing by sixteen, and writes the results to a block.
- `pulse_disk_control_port_line`: Waits on a pending condition, then pulses one line of the drive control port register low and back high with waits in between.
- `decode_amiga_track_sectors`: Waits for the MFM sync marker in the raw disk DMA buffer, decodes the odd and even bit-interleaved sector data, checks an XOR checksum, and copies each valid sector of 512 bytes to memory up to a limit.
- `step_head_to_target_track`: Sets or clears one drive control bit from the low bit of a value, then steps a track counter word toward a target by calling a helper until the two match.
- `frag_btst_beq_bsr_bra_clr_bset`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears the memory at a4, then sets bit 2 of the memory at a5, then jumps to another point in the code.
- `frag_bset_bsr_bclr_subq_bra`: Short code fragment that sets bit 1 of the memory at a5, then calls another routine, then clears bit 0 of the memory at a5, then calls another routine, then sets bit 0 of the memory at a5, then subtracts 1 from the memory at a4, then jumps to another point in the code.
- `frag_bclr_bsr_bset_addq_bra`: Short code fragment that clears bit 1 of the memory at a5, then calls another routine, then clears bit 0 of the memory at a5, then calls another routine, then sets bit 0 of the memory at a5, then adds 1 to the memory at a4, then jumps to another point in the code.
- `pulse_drive_control_pattern`: Writes a fixed control pattern to the drive control port, calls a routine, then writes a second pattern.
- `wait_for_beam_position_change`: Loops comparing a shared byte with its own increment, a test the decompiled form can never satisfy.
- `check_iff_form_then_process`: Compares the four-byte value at its pointer with the chunk identifier FORM. When it matches, it calls two routines to process the chunk; otherwise it returns without doing anything.
- `unpack_cmap_palette_words`: Searches a chunk list for the four-letter tag CMAP, then expands its packed three-byte colour entries into twelve-bit colour words in the palette area.
- `unpack_iff_body_chunk`: Finds the body chunk of an image and copies its data to the destination.
- `unpack_imploder_compressed_data`: Copies a fixed block of setup data into a low scratch area, then checks for the IMP! marker.
- `decompress_imp_chunk`: Decompresses a chunk of data tagged with the magic identifier 'IMP!'. It reads a 24-byte header from the source, copies six 32-bit words onto the stack as a lookup table, then processes a variable-length bitstream to emit either literal bytes or back-references into previously decompressed output, writing the result to a destination buffer.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `run_four_channel_playback_tick`: Runs once per tick when a sequencing flag is clear.
- `update_four_channel_audio`: Processes audio playback for four channels, updating sample pointers, applying volume slides, triggering notes, and managing playback step counters.
- `advance_sample_loop_for_channels`: Walks three sound channels and advances each sample pointer by a step, handling one-shot, forward loop and ping-pong reversal modes.
- `load_channel_pattern_fields`: Loads a channel's pattern entry from a table indexed by a row byte, copying a word pointer and two byte parameters into the channel record and clearing a flag.
- `apply_channel_slide_step`: Calls a helper to update a pointer, then when a reset flag is set clears two accumulator words, and otherwise adds a stored delta to a channel output word and advances an accumulator by a step each tick while it is nonzero.
- `read_next_channel_command_byte`: Clears two channel counters, then either counts down a hold delay or reads the next command byte from a stream and stores its parameter bytes, storing a hold count when the byte is negative.
- `start_channel_note_from_table`: Clears the effect state fields of the record when the trigger at offset 46 is set, then loads a sample header from a table row indexed by the trigger, copying the pointer and length into the record and computing the initial period from a lookup table.
- `update_channel_period_with_clamp`: Calls the eight effect helpers for one tick, adds the slide amount read at offset 58 to the channel period at offset 10, clamps the result to a floor of 95 and a ceiling of 5760, and stores the clamped value to the period output at offset 6 of the structure in a6 indexed by the repeat count saved at entry.
- `step_repeat_counter`: Reads a repeat count from offset 12 of the pointed-to record, and when it is nonzero increments the counter at offset 37 unless it already matches the value at offset 13, in which case it adds the count to the counter at offset 38.
- `update_entity_state_attributes`: Extracts a command index from a word at offset 50 of a structure in a2 and performs conditional operations based on that index.
- `slide_period_toward_note_target`: Looks up a target period from a table using a note value at offset 50, then moves the period at offset 10 toward that target by the step stored at offset 62, clearing the step and snapping the period to the target when reached, and returns the current period.
- `set_pitch_from_command_table`: Computes a table index from the command word and a byte in the caller's data, then loads the pitch value at that index into the record.
- `frag_move_neg_add_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then negates d0, then copies d0 to the memory at an offset from a2, then adds d0 to the memory at an offset from a2, then returns.
- `copy_value_and_accumulate`: Copies one record field into another and adds the same value to a third field.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then jumps to another point in the code.
- `ramp_level_from_control`: Adjusts a level counter from a control word: when the low nibble is zero it adds four times the high nibble capped at 255, otherwise it subtracts four times the control value floored at zero, and mirrors the result into a second field.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `calculate_and_update`: Performs a lookup-based calculation using values from a global table, applies a multiplier and bit shift, negates the result if needed, subtracts it from a value in memory, and updates two byte values in the structure.
- `advance_position_by_speed`: Latches a new speed when the control field is nonzero, then moves a 32-bit position by the speed scaled by 256 and reduces a fractional field by the speed scaled by 128.
- `frag_move_beq_clr_not_and_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then branches if the last result was zero, then clears the memory at an offset from a2, then copies d0 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then inverts d1, then masks the memory at a5 with d1, then returns.
- `frag_move_beq_cmp_bne_clr_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then branches if the last result was zero, then compares d0 with the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a2 (2 times in a row), then copies 0 to an indexed entry from a6, then returns.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then branches if the last result was zero, then clears the memory at an offset from a2, then copies d0 to the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2 (2 times in a row), then returns.
- `frag_move_subq_rts`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then returns.
- `scale_and_store_value`: Multiplies a value from a structure by four, caps it at 255, stores it back into the structure, then stores a scaled product into a destination pointed to by a register, and returns.
- `frag_move_cmpi_bcc_add_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then compares d0 with 31, then branches if the carry flag is clear, then adds a fixed memory address to d0, then copies d0 to the memory at an offset from a0, then returns.
- `step_secondary_envelope_pitch`: Advances the secondary envelope counter at offset 43 by comparing it to a segment length, reloading it from the length minus the step and adding a table value to the pitch at offset 10 when the segment ends, otherwise incrementing the counter.
- `step_primary_envelope_pitch`: Advances the primary envelope counter at offset 39 using its own record fields, reloading it and adding a lookup-table value to the pitch at offset 10 when the segment ends, otherwise incrementing the counter.
- `copy_sequence_entry_to_buffer`: Advances the sequence counter at offset 35, and when the segment ends fetches a byte from a table, negating the counter when the byte is negative, otherwise copying the long and word fields of a 64-byte entry from the table into the output buffer at a running offset and recording the entry index.
- `scale_position_into_buffer`: Calls one helper, copies a position word into a second field, and writes the high half of its product with a scale field into an output buffer at a running offset.
- `run_envelope_state_machine`: Advances the record's level envelope one step according to its state: a ramp up, a ramp down, a counted pause, or a timed hold, moving to the next state when each one finishes.
- `clear_global_flag_if_zero`: Writes zero back to a global variable only when it already holds zero, so the routine has no visible effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `search_and_replace_video_port`: Copies VHPOSR from custom chip offset a fixed address into the data register at a fixed address, then loops through memory starting at address 192 up to a fixed address checking each long for the value a fixed address.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then returns.
- `patch_trap_vectors_and_jump`: Writes an RTS opcode (20081) into two trap vector slots at offsets 14548 and 14786 of a base address, storing handler addresses alongside.
- `frag_lea_st_sf_rts`: Short code fragment that loads the address of a fixed memory address into a6, then sets a fixed memory address to all ones, then clears a fixed memory address, then returns.

### Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 242-289 (bytes 123904-148480)#unpacked (raw code file, load address unknown)

- `initialize_level_data`: Loads a word value from memory, multiplies it by 1280, stores the result in a register, adds a constant to get another address, performs addition operations on the register, and writes multiple values to offsets in a structure pointed to by a6.
- `setup_game_objects`: Loads a word value from memory, copies it to another register, multiplies the original register by 2560 and adds a constant to get one address, multiplies the copied register by 1920 and adds a constant to get another address, performs conditional checks on a bit in memory, and writes multiple values to offsets in a structure pointed to by a6.
- `frag_not_bne_lea_moveq_cmpi_beq_addq_br`: Short code fragment that inverts a fixed memory address, then branches if the last result was not zero, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 31 into d7, then compares a fixed memory address with 16, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_not_bne_lea_moveq_tst_beq_subq_bra`: Short code fragment that inverts a fixed memory address, then branches if the last result was not zero, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 31 into d7, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `process_color_components`: Clears a word value in memory, checks if another word equals 16, and if so, increments that word and processes color data from two pointers through a loop of 32 iterations, performing arithmetic operations on the components before storing results.
- `update_game_state`: Compares a byte value to 36, and if equal, decrements another byte and decrements a word value, then performs conditional arithmetic on several long values in memory before checking a bit in memory and writing multiple values to offsets in a structure pointed to by a6.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to d5, then returns.
- `configure_io_ports_2`: Writes specific byte values to CIA registers, shifts a byte value, and based on the carry flag, either clears or sets a bit in a memory location.
- `configure_io_ports`: Writes specific byte values to CIA registers, shifts a byte value, and based on the carry flag, either clears or sets a bit in a memory location, then performs bit manipulation on another register before writing it to a memory location.
- `generate_sprite_data`: Loads a word from memory, doubles it twice, uses the result as an offset to fetch two words from another table, adds constants to these values, stores them in memory locations, and writes multiple values to offsets in a structure pointed to by a6.
- `set_memory_values`: Loads a word value from memory, doubles it twice, swaps the bytes, adds a constant to get an address, stores this value at that address and at an offset, then sets a specific memory location to 65535.
- `decrement_and_branch_2`: Decrements a word value at offset 371a0 and branches if the result is not zero, otherwise increments another word value at offset 371a0 and performs conditional operations based on input conditions.
- `process_collision_data`: Loads data from two pointers using a word value as an offset, performs bit operations on the loaded values, checks if a byte is zero and branches if so, increments a counter, sets a bit in memory, and compares a word with another register.
- `process_input_data`: Loads byte values from memory locations, performs bit operations and comparisons, and stores results to specific memory addresses while updating counters and flags.
- `compare_byte_values`: Moves a byte value to another register, calculates an offset using a constant and another byte, loads a byte from memory at that offset, compares it with the original byte, and based on the result, decrements a counter or increments an offset.
- `handle_dma_operations`: Moves a byte value to another register, initializes a counter, checks if the byte is zero and branches if so, loads a long value from memory, performs bit shifts and operations on it, stores results in memory locations, and handles interrupt requests.

### Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 297-341 (bytes 152064-175104)#unpacked (raw code file, load address unknown)

- `copy_memory_blocks`: Copies 32-bit values between multiple memory regions using loop counters, then calls another routine to process additional data after copying.
- `copy_and_or_data`: Copies 17 rows of 26 words from one memory area to another, performing bitwise OR operations between corresponding words from the source and destination areas before storing the result.
- `initialize_coordinates`: Initializes coordinate data by writing specific word values to memory locations, with a loop that processes four iterations while incrementing pointers and adding fixed values to data registers.
- `frag_not_bne_lea_moveq_cmpi_beq_addq_br_2`: Short code fragment that inverts a fixed memory address, then branches if the last result was not zero, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads 7 into d7, then compares a fixed memory address with 16, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `update_color_components`: Performs bitwise operations on a memory location, branches conditionally based on a comparison, and processes color data by extracting and scaling components from source words.
- `process_color_components_2`: Processes color data by extracting and scaling individual components from source words, then combining them into a final color value stored in memory.
- `set_render_parameters`: Sets rendering parameters in a structure at offset 64 of a6 register when a specific bit is not set, including values for various memory locations and a pointer to an address.
- `initialize_render_context`: Initializes render context data by setting multiple memory locations with specific values, including pointers to addresses and word values, when a specific bit is not set.
- `update_frame_counter`: Updates frame counter and related values in memory, then processes data from a table based on conditions, setting various memory locations with calculated values.
- `decrement_and_branch`: Decrements a word value at offset 4e5da in memory and branches if the result is not zero, otherwise increments another word value at offset 4e5da and adds a constant to a word value at offset 4e614.
- `update_counter_and_position`: Increments a word value at offset 4e824, loads a word from a table, and performs arithmetic operations on it before storing results in memory locations, with conditional branches based on the computed values.
- `calculate_and_store_position`: Calculates position values using an offset from a table, stores these values in memory locations, and sets additional parameters when a specific bit is not set.
- `manage_rendering_state_2`: Decrements a word value at offset 4e880 and branches if the result is not zero, otherwise loads word values from a table, adds a constant to a word value at offset 4e882, and stores multiple words to memory locations.
- `manage_rendering_state`: Manages rendering state by updating counters and selecting values from tables based on current state, then setting various memory locations with calculated values.
- `update_state_and_load_values_2`: Decrements a word value at offset 4ea30 and branches if the result is not zero, otherwise loads word values from a table, performs arithmetic operations on them, and stores results to memory locations.
- `configure_graphics_state`: Adds a register value to a word at the pointer in a0, then computes an offset from two global table values (one multiplied by 160, the other shifted and masked) and stores it in a global variable.
- `update_state_and_load_values`: Updates a counter and selects values from a table based on current state, then loads these values into specific memory locations for further processing.
- `update_counter_and_mask_2`: Decrements a word value at offset 4ebf8 and branches if the result is not zero, otherwise loads word values from a table, performs arithmetic operations on them, and stores results to memory locations.
- `update_counter_and_mask`: Decrements a word value at offset 4edaa in memory and branches if the result is not zero, otherwise increments another word value at offset 4eda8, masks it with three, and stores a word from a table through a pointer.
- `update_input_state`: Updates input state by reading from a global variable, performing bit operations on the value, and storing results to specific global memory locations.
- `process_input_data_2`: Loads byte values from memory locations, performs bit operations and comparisons, and stores results to specific memory addresses while updating counters based on input conditions.
- `acknowledge_pending_interrupt_bits_2`: Reads the interrupt request register and, when certain pending bits are set, updates a control value and calls a helper, then writes the handled bits back to clear them.

### Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 352-458 (bytes 180224-235008)#unpacked (raw code file, load address unknown)

- `check_and_process_input`: Tests a global word variable and branches if not zero, then loads a pointer from a table using a calculated offset, and calls multiple routines in sequence.
- `process_input_and_update_state`: Checks several conditions based on memory values and input bytes, updates a global counter, and performs bit operations on memory locations while clearing and copying data between structures.
- `initialize_projectile_data`: Sets up projectile-related data in a structure pointed to by a6, including initializing coordinates, dimensions, and flags based on input values from a5, then returns.
- `initialize_tile_coordinates`: Processes input values through bit manipulation and arithmetic operations to compute tile coordinates, updates a global structure with calculated values, and sets up multiple data fields for tile rendering.
- `configure_render_settings_2_2`: Reads a word value from a global variable, performs bit manipulation and multiplication operations on it, then stores the results in multiple locations within a structure pointed to by a6.
- `copy_data_with_shifts`: Uses a shift operation to calculate an offset, then copies data from two different memory locations to two destinations using the calculated offset, storing word values at specific offsets.
- `handle_game_state_and_copy`: Handles different game states based on a global value, performs multiplication and addition operations, copies data between memory locations, and updates various counters and flags in memory.
- `calculate_offset_and_load_pointer`: Calculates an offset using shift and multiply operations based on input coordinates, then loads a pointer from a table at a calculated offset and returns it through register a0.
- `update_display_registers`: Processes input values through bitwise operations, loads data from a table using indexed addressing, and updates memory locations with specific values based on conditional checks.
- `update_hardware_registers`: Writes specific values to CIA control registers, performs bit manipulation on a register, and returns the masked result in the same register.
- `write_hardware_and_shift`: Writes specific values to hardware registers, performs bit manipulation on a register, and returns the masked result in the same register.
- `check_conditions_and_update_flags`: Checks multiple conditions involving memory values and input bytes, updates counters and flags, and calls another routine with a parameter while modifying data at specific memory locations.
- `handle_timer_and_call_subroutine`: Checks timer values and branches based on conditions, updates counters, and calls a subroutine with different parameters depending on the timer state.
- `compare_coordinates_and_update`: Compares input coordinates with stored values in a structure, updates flags when matches are found, and calls another routine with specific parameters after updating counters.
- `frag_move_subi_bmi_andi_add_jmp_rts`: Short code fragment that copies the memory at a0 to d7, then subtracts 62 from d7, then branches if the last result was negative, then masks d7 with 15, then adds d7 to d7 (2 times in a row), then copies d7 to a fixed memory address, then jumps to another point in the code, then returns.
- `increment_counter_and_call_subroutine`: Increments a counter and masks it with fifteen, then calls a subroutine with calculated parameters based on memory values and performs loop operations with a register.
- `frag_addq_andi_beq_rts_bsr_move_add_jmp`: Short code fragment that adds 1 to the memory at an offset from a5, then masks the memory at an offset from a5 with 7, then branches if the last result was zero, then returns, then calls another routine, then copies the memory at an offset from a5 to d4, then adds d4 to d4 (2 times in a row), then jumps to another point in the code, then returns.
- `initialize_collision_data`: Writes 16-bit values to memory locations in two structures, performing bit manipulation and arithmetic operations on a counter before incrementing pointers.
- `update_game_timer`: Updates a global timer variable based on conditions, then performs memory operations including table lookups and register updates, and finally returns.

### Dyna Blaster (1991)(Hudson Soft)[cr VF][t +11 ZNT].adf:blocks 1100-1372 (bytes 563200-702976)#unpacked (raw code file, load address unknown)

- `initialize_system_and_tables`: Sets hardware registers, calls three routines, clears a block of memory using a loop, and processes a data table to populate various memory locations based on specific byte values.
- `calculate_table_offset`: Calculates two different offsets based on the input in d0 and adds them to a base address in a5, then returns.
- `clear_memory_blocks`: Calls another routine, then uses a loop to fill two memory blocks starting at offsets of a5 and a5 plus 8400 with zeros.
- `update_table_values`: Calls another routine, then uses a loop to read values from a table using an offset derived from a byte at offset 7 of a structure and performs a bitwise OR to store these values into two 32-bit words at offsets 0 and 8400 of a destination structure in a5.
- `fill_table_from_source`: Copies bytes from a source table to a destination table, incrementing a byte value for each entry until a byte of all ones is encountered.
- `initialize_hardware_and_tables`: Sets a CIA register, configures several hardware registers, and populates a table with specific values derived from a calculation involving a nibble-based bit manipulation.
- `calculate_table_indices`: Performs division and bit shifting operations on a word value from memory, then stores 16-bit values at specific offsets in a table structure.
- `generate_lookup_values`: Processes a word value through bitwise operations to generate two lookup values, then stores these values along with fixed constants at memory locations relative to a6.
- `swap_and_store_values`: Swaps the byte order of two 32-bit values and stores them in reverse order, then performs conditional operations based on a bit test before storing additional values.
- `generate_lookup_tables`: Fills a table starting at offset 192 with values calculated via division, populates a second table starting at offset 8116 with bit-rotated bytes, and populates a third table starting at offset 8772 with incrementing 16-bit values.
- `perform_bit_manipulation_and_scaling`: Performs a loop of bitwise XOR operations and shifts on a value, then returns a result that is either a bitwise mask or a scaled product of the input.
- `update_table_values_2`: Processes a sequence of word values from a memory location, performing addition and bitwise AND operations with constants, and repeats this operation 74 times.
- `process_collision_data_2`: Reads word values from a memory location, performs arithmetic and multiplication operations, applies bit shifts and comparisons, and writes byte values to two memory locations based on the results.
- `reset_audio_and_data`: Initializes a structure, loops to clear a table of values, sets several hardware registers including audio volumes and DMA control, and clears several bytes and words in a global area.
- `update_audio_hardware_channels`: Updates the four Amiga audio channel registers by calling a routine for each channel with specific parameters, then calculates a scaled value from a table and writes it to a global variable.
- `process_command_and_update_audio_hardware`: Extracts a command type from a structure in a6, uses it to index a table to update various fields in the structure, and performs conditional logic to update audio hardware registers and DMA settings.
- `dispatch_scaled_value_command`: Extracts a nibble from a byte at offset 2 of a structure in a6 to determine a command type, then branches to specific handlers for values 1 through 6, 7, a, or e, or performs a data transfer from offset 16 of the structure to offset 6 of a structure in a5.
- `process_scaled_command_value`: Extracts a nibble from a byte at offset 3 of a structure in a6 to determine a command type, then performs arithmetic on a 16-bit value at offset 16 of the structure based on a lookup table or specific constant bounds, and finally stores the result at offset 6 of a structure in a5.
- `update_scaled_value_and_table_2`: Searches a table for a value matching a masked 16-bit field, updates a 16-bit value in a structure, and sets a byte at offset 22 based on a comparison.
- `update_scaled_value_and_table`: Updates a 16-bit value in a structure by adding or subtracting a byte from offset 23, manages a counter at offset 24, and performs a table lookup to store a 16-bit result into offset 6 of a structure in a5.
- `update_scaled_value`: Calculates a value by scaling a byte from a table or applying a bit-shift multiplier based on flags in a structure, adds this result to a 16-bit integer at offset 16 of another structure, and updates a byte at offset 27 of the input structure using a shifted value from offset 26.
- `process_input_command_data`: Reads a command byte from a structure, branches to specific handlers based on its value, and updates various structure fields or hardware status bits.
- `modify_structure_fields`: Updates various fields in a structure, including bitwise operations on offset 3 and offset 30, and performs conditional logic involving a global variable and DMA controller registers.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_cmpi_bne_move_movea_tst_rts`: Short code fragment that merges 24586 into the memory at a0, then compares d0 with 17, then branches if the last result was not zero, then copies 81 to the memory at a0, then copies the top of the stack to a0, then tests d0, then returns.
