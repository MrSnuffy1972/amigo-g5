# Game 3473 (Dungeons, Amethysts, Alchemists 'n' Everythin'): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03473). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910320 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 72 of 72 named (0 author symbols), 72 of 72 described (17 by rule, 52 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1241 of 1241 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 32768 bytes, 8 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3842 of 3843 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 494 |
| code | 12618 |
| data | 301011 |
| padding | 2277 |
| unused | 593920 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:FUCKTHISSHIT! | 1 | 99 | 3 |
| Type | 2 | 401 | 5 |
| LoadDAA | 1 | 290 | 8 |
| Wait | 2 | 392 | 12 |
| Disk-Validator | 1 | 386 | 1 |
| Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 175 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1910 | 25 |
| Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:FUCKTHISSHIT!#unpacked | 1 | 175 | 8 |

## Cases handled

- Dungeons, Amethysts, Alchemists 'n' Everythin'/Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:DAA.prg: high-entropy data file (7.95 bits/byte), classified as packed data
- runtime segment an address: 164 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 710 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Dungeons, Amethysts, Alchemists 'n' Everythin'/Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:FUCKTHISSHIT!: crunched executable unpacked with ancient scan (TetraPack 2.2 (xfd), 4456 -> 32768 bytes), 5 of 5 windows confirmed in reference RAM, loaded at an address: recovered as u9
- Dungeons, Amethysts, Alchemists 'n' Everythin'/Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:c/LoadDAA: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 32768 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:FUCKTHISSHIT!

- `process_bit_shifts_4`: Processes bit-shifted data values by reading from memory, storing byte components to a target location, and performing logical right rotations on data.
- `process_shifted_values`: Processes bit-shifted data values by reading from memory, storing byte components to a target location, and performing logical right rotation operations on the data.
- `process_bit_shifts`: Processes bit shifts and recursive calls based on conditional checks, performing logical operations and looping through a counter.

### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `read_type_with_validation`: If the flag at offset 612 of the structure in a2 is nonzero, computes an address from offset 124 of a4 shifted right by 2 bits and reads it via type code 16 with the object at offset 296.
- `read_type_until_delimiter`: Reads a value from the buffer in a1 via another routine with type code 16 and the object at offset 224 of the structure in a2.
- `free_type_pair_entries`: If the long at offset 604 of the structure in a2 is nonzero, passes it as an argument along with the pointers at offsets 244 and 252 to another routine via a function pointer in a5.

### LoadDAA

- `initialize_game_subsystems`: Initializes core game subsystems by allocating memory for graphics and data structures, opening essential libraries, and setting up global pointers.
- `process_bit_shifts_5`: Processes conditional bit operations and table lookups using indexed access, performing recursive calls while decrementing counters.
- `load_level_data`: Reads and decodes 16-bit pixel values from a compressed data stream into a graphics buffer, then copies a block of data from one memory location to another using a nested loop structure.
- `update_pointer_data`: Updates pointer-based data by copying bytes from one location to another, with conditional checks and loop iterations.
- `iterate_with_conditions_2`: Executes conditional loops with bit operations, processes table lookups using indexed access, and performs recursive calls while decrementing counter values.
- `frag_lsl_bne_move_roxl_rts`: Short code fragment that shifts d3 left by 1, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then rotates d3 left through the extend flag by 1, then returns.
- `iterate_with_conditions`: Iterates through a loop with conditional branches, performing bit operations and recursive calls while decrementing counters.
- `frag_move_movea_clr_dbra_rts`: Short code fragment that copies 9999 to d0, then copies a location in the code to a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### Wait

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value in a field, writes a header with that value, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_character_data`: Initializes multiple fields in a character data structure, including counters and flags, then performs conditional operations based on data from tables.
- `update_character_data`: Reads character data from a table using indexed offsets, updates multiple fields in a structure, and performs conditional operations based on character values.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_position_components_2`: Calculates position values by performing arithmetic operations on memory data, stores intermediate results to structure offsets, and handles conditional execution paths.
- `validate_and_store_digit`: Reads a byte value from a table using an index, checks if it's a decimal digit, and stores the converted value in a global variable.
- `validate_digit_range`: Checks if a character from a buffer falls within the decimal digit range 0-9, and sets a flag based on the result.
- `update_position_components`: Reads byte values from a table using an index, adjusts them by subtracting 48, stores the results in global variables, and performs conditional jumps based on comparison with constants 24 and 60.
- `process_game_loop`: Manages game loop state by updating counters and performing conditional jumps, with calls to hardware or system routines for input/output operations.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Disk-Validator

- `initialize_disk_validator`: Sets up disk validation parameters including buffer pointers and counters, initializes data structures, and prepares for disk access operations.

### Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_and_restore_registers`: Saves all general purpose and address registers to the stack, sets up a program counter relative address as a base pointer, stores it to a fixed memory location, then executes a system trap before restoring all registers.
- `initialize_hardware`: Sets up custom hardware registers including display and DMA control, saves current processor state, and configures interrupt handling before entering a main loop.
- `process_input_buffer`: Reads input data from a buffer and updates state variables based on the read values, then writes processed data to memory locations.
- `initialize_rendering_data`: Sets up rendering-related pointers and initializes loop counters for processing graphical elements in a grid pattern.
- `frag_subi_beq_asl_lea_adda_movea_bsr_mo`: Short code fragment that subtracts 32 from d0, then branches if the last result was zero, then shifts d0 left by 3, then loads the address of the memory at an offset from a6 into a1, then adds d0 to a1, then copies the memory at an offset from a6 to a0, then calls another routine, then copies a0 to the memory at an offset from a6, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (8 times in a row), then adds 1 to a0, then returns.
- `toggle_keyboard_clock`: Reads the keyboard serial register, sets bit 6 of the keyboard control register, waits for a delay loop, then clears bit 6 of the keyboard control register.
- `populate_address_table`: Copies memory addresses into a table structure, storing both high and low bytes of each address in sequential locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_movea_jsr_jmp`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_system_resources`: Allocates memory blocks for system resources, initializes global variables with specific values, and sets up table entries with data from a fixed location.
- `frag_lsl_bne_move_roxl_rts_2_2`: Short code fragment that shifts d3 left by 1, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to another location.
- `initialize_status_flags`: Initializes several status flags in a structure pointed to by a4, clears a global variable, and performs conditional operations based on values in the structure before calling other routines.
- `clear_structure_blocks`: Clears memory blocks in a structure array by setting multiple longword locations to zero and advancing pointers through a loop that iterates 9 times.
- `process_game_state`: Updates game state variables based on input conditions and performs conditional operations including memory writes and subroutine calls.
- `process_data_chunks`: Processes data chunks from a file by reading bytes, combining them into words, and copying the results to memory locations while also handling another data section.
- `frag_movem_bsr_move_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then copies 10 to d0, then calls another routine, then returns.
- `decode_literal_or_match_copy`: Reads a control bit via a helper routine; if clear, returns immediately.
- `frag_lsl_bne_move_roxl_rts_2`: Short code fragment that shifts d3 left by 1, then branches if the last result was not zero, then copies the memory at a0 (advancing a0) to d3, then rotates d3 left through the extend flag by 1, then returns.
- `process_bit_sequence`: Processes a bit sequence by shifting and testing bits, calling other routines to handle specific operations based on the bit values.
- `handle_message_loop`: Handles message processing in a loop that waits for messages, processes them based on type, and performs cleanup operations when specific message types are received.
- `frag_moveq_rts_movea_bra`: Short code fragment that loads 0 into d0, then returns, then copies a fixed memory address to a7, then jumps to another point in the code.
- `frag_move_movea_clr_dbra_rts_2`: Short code fragment that copies 9999 to d0, then copies a location in the code to a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `validate_character`: Validates if a character is one of several specific control characters or null, returning 1 for valid characters and 0 otherwise.
- `check_alphabetic_range`: Checks if a word value falls within specific alphabetic ranges, returning 1 if it does and 0 otherwise.
- `transform_and_filter`: Transforms characters by converting them to lowercase if they are within certain ranges, filtering out specific characters and copying results to a destination buffer.
- `compare_string_segments`: Compares two string segments character by character until a mismatch is found or a null terminator is reached, returning 0 for mismatch and 1 for match.
- `transform_and_filter_2`: Transforms characters by converting them to lowercase if they are within certain ranges, filtering out specific characters and copying results.
- `find_character_sequence`: Finds a character sequence in a string by testing for null terminators and specific byte values, returning the found character or zero if not found.
- `frag_lea_bsr_moveq`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then loads 10 into d1, then loads 0 into d7.
- `update_and_copy_data_2`: Updates data structures by copying memory blocks and handling incrementing counters, performing different operations based on input values.
- `frag_movem_bsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies 10 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `handle_message_loop_2`: Handles message processing in a loop that waits for messages, processes them based on type, and performs cleanup operations when specific messages are received.
- `update_and_copy_data`: Updates data structures by copying memory blocks and handling incrementing counters, performing different operations based on input values and global state variables.

### Dungeons, Amethysts, Alchemists 'n' Everythin'.adf:FUCKTHISSHIT!#unpacked

- `save_and_restore_registers_2`: Saves all general purpose and address registers to the stack, sets up a program counter relative address as a base pointer, stores it to a fixed memory location, then executes a system trap before restoring all registers.
- `initialize_hardware_2`: Sets up custom hardware registers including display and DMA control, saves current processor state, configures interrupt handling, and manages keyboard input processing with multiple initialization steps.
- `initialize_buffer_sequence`: Initializes a buffer sequence by loading data from a table and setting up pointers, then performs a loop of memory operations using shift and mask calculations.
- `populate_grid_data`: Populates grid data by iterating through rows and columns, calling another routine for each cell, and updating memory addresses in a loop.
- `frag_subi_beq_asl_lea_adda_movea_bsr_mo_2`: Short code fragment that subtracts 32 from d0, then branches if the last result was zero, then shifts d0 left by 3, then loads the address of the memory at an offset from a6 into a1, then adds d0 to a1, then copies the memory at an offset from a6 to a0, then calls another routine, then copies a0 to the memory at an offset from a6, then returns.
- `frag_move_addq_rts_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (8 times in a row), then adds 1 to a0, then returns.
- `poll_keyboard_input`: Reads a byte from the keyboard serial register and writes it to the keyboard control register with bit 6 set, then performs a delay loop before clearing bit 6 of the control register.
- `store_address_pairs`: Stores address pairs in memory by loading addresses from specific offsets, extracting low and high words, and writing them to designated memory locations.
