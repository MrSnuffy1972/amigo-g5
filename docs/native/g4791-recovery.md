# Game 4791 (Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04791). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802304 top-level bytes in 177 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 730 raw-word lines |
| Functions named and described | pass, 83 of 83 named (0 author symbols), 83 of 83 described (58 by rule, 25 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 215 of 1027 instructions identical in start and length, 664 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 997968 |
| code | 3938 |
| data | 254948 |
| padding | 48298 |
| unused | 497152 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:level5enemies | 1 | 99 | 10 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:n2 | 1 | 41 | 3 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:n5 | 1 | 47 | 4 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:n6 | 1 | 47 | 4 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:t2 | 2 | 49 | 3 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:level2enemies | 1 | 53 | 4 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:t5 | 1 | 49 | 3 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:t6 | 1 | 52 | 4 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:level6enemies | 1 | 78 | 5 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:level4enemies | 1 | 190 | 20 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:level3enemies | 1 | 130 | 9 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:n3 | 1 | 47 | 4 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:n4 | 1 | 47 | 4 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:t3 | 1 | 49 | 3 |
| Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:t4 | 1 | 49 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |

## Cases handled

- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 00C0) A7=an address (A7)=an address, slid to exec.library -an address): 557 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)/Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it
- Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)/Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf: boot area holds bytes but the checksum is invalid, so Kickstart never runs it

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:level5enemies

- `frag_ori`: Short code fragment that merges 36 into d0, then merges 64 into d0, then merges 132 into d0, then merges 192 into d0, then merges 4 into d0, then merges 56 into d0, then merges 104 into d0, then merges 108 into d0, then merges 112 into d0.
- `frag_ori_2`: Short code fragment that merges 144 into d0, then merges 208 into d0, then merges 16 into d0, then merges 80 into d0, then merges 144 into d0, then merges 208 into d0, then merges 0 into d0.
- `toggle_bits_and_modify`: Toggles specific bits in a byte value based on register contents, performs arithmetic operations on short and long values, and updates the byte value through multiple bit manipulation steps.
- `bit_toggle_with_condition`: Executes a series of bit toggling operations on a byte value using register indices, performs a conditional assignment when a value equals itself, and then continues with additional bit manipulations.
- `xor_and_conditional_assign`: XORs a long value with a constant, performs multiple bit manipulation operations on a byte value using register indices, and conditionally assigns a register value to the memory location when the value equals itself.
- `conditional_assign_and_toggle`: Checks if a long value equals itself and conditionally assigns a register value to the memory location, then performs bit toggling operations on the byte value using a register index.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:n2

- `frag_ori_3`: Short code fragment that merges 20 into d0, then merges 0 into d0, then merges 224 into d0, then merges 56 into d0 (2 times in a row).
- `frag_ori_4`: Short code fragment that merges 20 into d0, then merges 136 into d0, then merges 188 into d0, then merges 0 into d0 (5 times in a row), then merges 136 into d0.
- `load_and_store_data`: Loads values from two specific memory locations using an offset and stores them sequentially on the stack, with conditional logic affecting the number of stores and the final stack layout.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:n5

- `frag_ori_5`: Short code fragment that merges 20 into d0, then merges 56 into d0, then merges 52 into d0, then merges 80 into d0 (2 times in a row).
- `frag_ori_6`: Short code fragment that merges 0 into d0 (5 times in a row), then merges 44 into d0, then merges 0 into d0 (3 times in a row).
- `frag_ori_7`: Short code fragment that merges 0 into d0 (4 times in a row), then merges 20 into d0, then merges 0 into d0.
- `load_and_store_data_3`: Loads values from two specific memory locations and stores them onto the stack, with conditional logic affecting the number of stored values based on flag states.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:n6

- `frag_ori_8`: Short code fragment that merges 20 into d0, then merges 56 into d0, then merges 40 into d0, then merges 80 into d0 (2 times in a row).
- `frag_ori_9`: Short code fragment that merges 44 into d0, then merges 0 into d0 (3 times in a row), then merges 160 into d0, then merges 0 into d0 (2 times in a row), then merges 204 into d0, then merges 0 into d0.
- `frag_ori_10`: Short code fragment that merges 0 into d0 (5 times in a row), then merges 8 into d0.
- `load_and_store_data_4`: Loads values from two specific memory locations and stores them onto the stack in sequence, with conditional logic affecting the number of stored values based on flag states.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:t2

- `decrement_counter`: Decrements a 32-bit value at offset 256 of a global structure by 6, then stores the result back to the same location.
- `frag_ori_11`: Short code fragment that merges 82 into d0, then merges 194 into d0, then merges 242 into d0, then merges 0 into d0 (5 times in a row), then merges 186 into d0.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:level2enemies

- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_12`: Short code fragment that merges 216 into d0, then merges 24 into d0, then merges 88 into d0, then merges 0 into d0.
- `update_enemy_position`: Updates multiple position and velocity components of an enemy object using arithmetic operations on structured data, then modifies a counter and performs a subtraction with a buffer element.
- `update_enemy_data`: Updates multiple fields in a data structure pointed to by a0, including bitwise operations on flags, arithmetic calculations involving division and modulo, and decrementing values at specific offsets.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:t5

- `adjust_character_position`: Modifies a character's position by subtracting a calculated value from a byte at a specific offset, where the calculation depends on comparing two integer values.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:t6

- `combine_coordinates`: Performs bitwise AND operation on a global variable with data at a specific memory location, then updates coordinate values by adding related values from different memory locations.
- `frag_ori_13`: Short code fragment that merges 90 into d0, then merges 0 into d0 (3 times in a row), then merges 202 into d0, then merges 0 into d0 (2 times in a row), then merges 242 into d0, then merges 0 into d0.
- `frag_ori_14`: Short code fragment that merges 0 into d0 (5 times in a row), then merges 196 into d0.
- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 2 of 3).adf:level6enemies

- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `update_enemy_state`: Reads a byte from a global variable at offset 12 of a structure in a6, writes it to another global variable at offset 8 of the same structure, and then returns.
- `load_enemy_data`: Loads enemy configuration data from a table using an index from a global variable, then stores the result in another global variable.
- `load_enemy_data_2`: Loads enemy-related data from a table using an index from a global variable and stores the result in another global variable.
- `undecodable_bytes_11`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:level4enemies

- `undecodable_bytes_12`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_13`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_14`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_15`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_15`: Short code fragment that merges 60 into d0, then merges 124 into d0, then merges 188 into d0, then merges 0 into d0.
- `frag_ori_16`: Short code fragment that merges 252 into d0, then merges 60 into d0, then merges 124 into d0, then merges 188 into d0, then merges 252 into d0, then merges 60 into d0, then merges 124 into d0, then merges 188 into d0, then merges 252 into d0, then merges 0 into d0.
- `load_enemy_data_3`: Loads enemy configuration data from a table using an index from a global variable, then stores the result in another global variable.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_17`: Short code fragment that merges 60 into d0, then merges 124 into d0, then merges 188 into d0, then merges 252 into d0, then merges 0 into d0.
- `frag_ori_18`: Short code fragment that merges 60 into d0, then merges 124 into d0, then merges 188 into d0, then merges 252 into d0, then merges 60 into d0, then merges 124 into d0, then merges 0 into d0.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_19`: Short code fragment that merges 188 into d0, then merges 252 into d0, then merges 60 into d0, then merges 124 into d0, then merges 188 into d0, then merges 252 into d0, then merges 60 into d0, then merges 0 into d0.
- `load_enemy_data_4`: Loads a byte from a table at offset 20 of a structure in a6 and stores it through a pointer in a1, then returns.
- `undecodable_bytes_16`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `set_flag_and_exit`: Sets a global variable to 1 and then exits the routine.
- `frag_ori_20`: Short code fragment that merges 60 into d0, then merges 124 into d0, then merges 188 into d0, then merges 0 into d0.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:level3enemies

- `frag_ori_21`: Short code fragment that merges 32 into d0, then merges 148 into d0, then merges 208 into d0, then merges 0 into d0, then merges 80 into d0, then merges 124 into d0, then merges 184 into d0, then merges 228 into d0.
- `undecodable_bytes_17`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_structure`: Writes the same value to multiple offsets within a structure pointed to by a global variable, including an offset of 257 bytes from the base address.
- `undecodable_bytes_18`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `populate_table`: Writes identical values to four consecutive memory locations in a structure referenced through a global variable, with the final write targeting an offset of 257 bytes from the base address.
- `generate_pattern`: Applies bitwise OR operations with various constants to data register d0 in sequence, repeating the same pattern of operations multiple times before ending.
- `undecodable_bytes_19`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `create_mask_sequence`: Performs a series of bitwise OR operations on data register d0 using specific constant values, repeating the same sequence of operations and ending with a zero operation.
- `undecodable_bytes_20`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:n3

- `undecodable_bytes_21`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_22`: Short code fragment that merges 0 into d0 (2 times in a row), then merges 44 into d0, then merges 248 into d0, then merges 0 into d0 (5 times in a row).
- `frag_ori_23`: Short code fragment that merges 0 into d0 (2 times in a row), then merges 68 into d0, then merges 0 into d0 (3 times in a row).
- `load_and_store_data_2`: Loads values from two specific memory locations using a base pointer and stores them onto the stack.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:n4

- `frag_ori_24`: Short code fragment that merges 20 into d0, then merges 56 into d0, then merges 88 into d0, then merges 80 into d0 (2 times in a row).
- `frag_ori_25`: Short code fragment that merges 0 into d0 (4 times in a row), then merges 44 into d0, then merges 0 into d0 (4 times in a row).
- `frag_ori_26`: Short code fragment that merges 0 into d0 (3 times in a row), then merges 56 into d0, then merges 0 into d0 (2 times in a row).
- `store_and_branch`: Reads a value from a global table at offset 11565 and stores it twice on the stack, then conditionally stores additional values based on flag states before writing another value from the same table to the stack.

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:t3

- `initialize_system`: Sets up system state by initializing a global variable with a bitwise OR operation between a value from a register and the current value at a specific offset, then exits.
- `undecodable_bytes_22`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_27`: Short code fragment that merges 0 into d0 (2 times in a row), then merges 196 into d0, then merges 0 into d0 (3 times in a row).

### Teenage Mutant Ninja Turtles (1990)(Ultra Games)(US)(Disk 3 of 3).adf:t4

- `undecodable_bytes_23`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_24`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_25`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
