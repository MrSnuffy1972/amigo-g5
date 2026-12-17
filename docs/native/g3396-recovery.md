# Game 3396 (dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03396). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901872 top-level bytes in 32 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 34 of 34 named (0 author symbols), 34 of 34 described (6 by rule, 15 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 221 of 221 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 833 of 833 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 14144 |
| code | 916 |
| data | 257216 |
| padding | 2908 |
| unused | 626688 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:VC | 1 | 185 | 3 |
| Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:bootblock | 1 | 22 | 1 |
| logged disk load from Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf boot-block load | 1 | 498 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |

## Cases handled

- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:SPRITES1.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (57134 -> 153664 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:BLKS.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (57742 -> 131072 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:INTRO.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (7762 -> 48032 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:MAP.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (7592 -> 18720 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:MUSIC.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (17578 -> 39236 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:HEIGHT.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (1452 -> 32768 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:TITLEPIC.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (29036 -> 51264 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:END.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (11226 -> 40992 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:FONT.POTYF: Imploder Data (xfd)-packed, unpacked with ancient (926 -> 2592 bytes)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf: 1 logged loads cover 0 bytes of the image
- dizzy in prince of the yolkfolk (1992)(codemasters)[cr action][f aga action][t action]/Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf: blocks 11-21 (bytes 5632-11264) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:VC

- `setup_stack_and_interrupt`: Updates a data register with a constant value, sets up the stack pointer to a fixed address, loads a pointer from program memory into an address register, stores that pointer at a specific memory location, and then invokes a system trap.
- `initialize_hardware`: Initializes Amiga hardware registers including DMA control, interrupt enable, and color settings.
- `decode_compressed_data`: Decompresses data using a custom bit-based algorithm, reading compressed bytes from a source pointer and writing decompressed bytes to a destination buffer.

### Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf:bootblock

- `allocate_and_execute`: Allocates memory using a system call and stores the result in a global variable.

### logged disk load from Dizzy in Prince of the Yolkfolk (1992)(Codemasters)[cr Action][f AGA Action][t Action].adf boot-block load

- `initialize_memory_and_loop`: Initializes memory by clearing a range of locations, sets up stack pointer and registers, and enters an infinite loop that copies data from one address to another while monitoring a hardware register.
- `initialize_hardware_and_copy_block`: Writes constants to a global and to a CIA-B register, saves two address values into globals and calls several routines.
- `set_clear_byte_flags`: Computes a byte address from an address register plus a fixed offset, sets bits 6, 5, 4 and 3, then clears bits 7 and 3, leaving the other bits unchanged.
- `set_clear_byte_bits`: Sets bit 7 of a byte at an input address register plus 256, then sets, clears and sets bit 3 of it, leaving the other bits unchanged.
- `compute_hash_and_lookup`: Computes a hash value from a string using multiplication and addition, then performs a table lookup with the hash value.
- `compare_and_copy`: Compares bytes from two strings and copies data when they match, updating a global variable with a specific value before returning.
- `divide_index_and_compare`: Divides a value by eleven and compares the quotient's low word with a stored word in a structure.
- `bit_field_operations`: Performs bitwise operations on a memory location based on comparisons between shifted values.
- `frag_move_bra_rts`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 84 to the memory at an offset from a3, then copies 64 to the memory at an offset from a3, then jumps to another point in the code, then returns.
- `frag_move_btst_beq_bclr_rts`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 100 to the memory at an offset from a3, then copies 8 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a3, then returns.
- `toggle_bit_while_status_set`: Sets bit 1 of a control byte, then repeatedly pulses bit 0 and calls a helper while a status bit in a global stays set.
- `configure_disk_sync_transfer`: Sets DMA and disk control registers, writes the standard disk sync word and a data pointer taken from a structure, and starts the transfer.
- `process_data_block`: Processes a data block by comparing word values, performing bitwise operations on longwords, and checking equality against a reference value before returning.
- `frag_move_dbra_pea_jmp`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies 96 to a fixed memory address, then copies 20085 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then jumps to the address in a2.
- `clear_and_test_joystick`: Clears a 16-bit value at a specific memory location and tests a bit in a hardware register, branching if the bit is set.
- `validate_and_sync`: Validates a byte value against a specific constant after bitwise manipulation, updates a global variable if validation passes, then performs a vertical retrace synchronization loop by polling a hardware register.
- `decode_compressed_data_2`: Decompresses compressed data from a source pointer to a destination buffer using a custom bit-based decompression algorithm, handling multiple decoding modes based on extracted bits.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_eor_pea_move_lea`: Short code fragment that exclusive-ors d6 into the memory at a6, then exclusive-ors d6 into the memory at an offset from a6, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0.
- `frag_move_subq_bne`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d0, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `xor_memory_blocks`: XORs data in two memory blocks with a counter value and stores the result back to the blocks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_clear_memory_blocks`: Copies a block of longwords from the source at a0 to the destination at a1 in reverse or forward direction depending on pointer comparison, using the byte count in d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_encryption_state`: Updates two consecutive longwords in a global data structure by XOR-ing each with the sum of the first word and a global value, then repeats the same operation on a second structure loaded from offset 10 of the stack.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_addq_andi_rte`: Short code fragment that restores saved registers from the stack, then adds 4 to a7, then masks the top of the stack with 32767, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_jsr_movem_rte`: Short code fragment that branches if the last result was not zero, then calls the routine whose address is in a2, then restores saved registers from the stack, then returns from the exception.
- `update_obfuscated_value`: Performs XOR operations on two longwords in a structure using a data register, calculates a value using multiple registers and stack values, and adds the result to a longword at an offset in the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_addq_andi_rte`: Short code fragment that restores saved registers from the stack, then adds 4 to a7, then masks the top of the stack with 32767, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_jsr_movem_rte_2`: Short code fragment that branches if the last result was not zero, then calls the routine whose address is in a2, then restores saved registers from the stack, then returns from the exception.
- `update_obfuscated_value_2`: Performs XOR operations on two longwords in a structure using a data register, calculates a value using multiple registers and stack values, and adds the result to a longword at an offset in the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_eor_rte`: Short code fragment that adds d6 to d0, then adds d6 to d1, then exclusive-ors d1 into d6, then exclusive-ors d2 into d6, then exclusive-ors d6 into the memory at a6, then exclusive-ors d6 into the memory at an offset from a6, then adds d6 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_eor_add_rte`: Short code fragment that exclusive-ors d1 into d6, then exclusive-ors d2 into d6, then exclusive-ors d6 into the memory at a6, then exclusive-ors d6 into the memory at an offset from a6, then adds d6 to a fixed memory address, then returns from the exception.
